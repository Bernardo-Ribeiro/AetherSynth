"""
AetherSynth Headless Vision AI Worker
=====================================
Runs camera capture (640x360 MJPG), MediaPipe HandLandmarker + 1-Euro Filter,
MLP chord classifier, Harmony AI key detection, Rhythm Pulse detector, and
Training Guide completely headless — zero OpenCV UI drawing on CPU.

Outputs:
  1. Zero-copy double-buffered RGB frames in /dev/shm/aethersynth_cam.shm
     for instant GPU texture upload by the Rust eframe/egui cockpit.
  2. Lightweight UDP JSON packets to Rust Audio & UI Engine (127.0.0.1:8765).
Listens:
  - Control commands from Rust UI on UDP 127.0.0.1:8766.
"""

import json
import mmap
import os
import signal
import socket
import struct
import sys
import tempfile
import time
from typing import Dict, List, Optional

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))

import cv2
import numpy as np

from academy import MozziAcademySession
from gestures import (
    ChordDetection,
    ChordInterpreter,
    HolographicVirtualKeyboard,
    MLPChordClassifier,
    SCALES,
    SHAPE_CLASSES,
    get_note_name,
)
from harmony_ai import HarmonyKeyDetector, chord_tones_for
from rhythm import RhythmPulseDetector
from tracker import HandData, HandTracker, ThreadedCamera, probe_available_cameras
from udp_client import AudioEngineClient

CAM_W, CAM_H = 640, 360
SHM_MAGIC = 0x41455448  # "AETH"
HEADER_SIZE = 16
FRAME_BYTES = CAM_W * CAM_H * 3
SHM_TOTAL_BYTES = HEADER_SIZE + 2 * FRAME_BYTES
DEFAULT_SHM_PATH = (
    "/dev/shm/aethersynth_cam.shm"
    if (sys.platform.startswith("linux") and os.path.isdir("/dev/shm"))
    else os.path.join(tempfile.gettempdir(), "aethersynth_cam.shm")
)

SCALE_NAMES = list(SCALES.keys())
CHROMATIC_NOTES = [60, 61, 62, 63, 64, 65, 66, 67, 68, 69, 70, 71, 72]

# Normalized pad strip matching Rust GPU stage renderer (top of camera viewport)
PAD_X0 = 0.04
PAD_X1 = 0.96
PAD_Y0 = 0.04
PAD_Y1 = 0.24


class SharedCameraFrameWriter:
    """Cross-platform lock-free double-buffered RGB frame publisher via mmap (Linux/macOS/Windows)."""

    def __init__(self, path: str = DEFAULT_SHM_PATH):
        self.path = path
        self.seq = 0
        flags = os.O_CREAT | os.O_RDWR | getattr(os, "O_BINARY", 0)
        fd = os.open(self.path, flags, 0o600)
        os.ftruncate(fd, SHM_TOTAL_BYTES)
        self.mm = mmap.mmap(fd, SHM_TOTAL_BYTES, access=mmap.ACCESS_WRITE)
        os.close(fd)
        struct.pack_into("<IIII", self.mm, 0, SHM_MAGIC, CAM_W, CAM_H, 0)

    def publish_rgb(self, rgb_frame: np.ndarray):
        next_seq = (self.seq + 1) & 0xFFFF_FFFF
        if next_seq == 0:
            next_seq = 1
        slot = next_seq & 1
        offset = HEADER_SIZE + slot * FRAME_BYTES
        raw = np.ascontiguousarray(rgb_frame, dtype=np.uint8).tobytes()
        if len(raw) == FRAME_BYTES:
            self.mm[offset : offset + FRAME_BYTES] = raw
            struct.pack_into("<IIII", self.mm, 0, SHM_MAGIC, CAM_W, CAM_H, next_seq)
            self.seq = next_seq

    def close(self):
        try:
            self.mm.close()
        except Exception:
            pass


def normalize_to_16_9(frame_bgr: np.ndarray) -> np.ndarray:
    """Crop/resize camera frame to exact 640x360 (16:9) without stretching."""
    h, w = frame_bgr.shape[:2]
    if w == CAM_W and h == CAM_H:
        return frame_bgr
    # Center-crop to 16:9 aspect first, then downscale/copy to 640x360
    target_aspect = CAM_W / CAM_H
    cur_aspect = w / max(1, h)
    if cur_aspect > target_aspect + 0.02:
        new_w = int(round(h * target_aspect))
        x0 = max(0, (w - new_w) // 2)
        cropped = frame_bgr[:, x0 : x0 + new_w]
    elif cur_aspect < target_aspect - 0.02:
        new_h = int(round(w / target_aspect))
        y0 = max(0, (h - new_h) // 2)
        cropped = frame_bgr[y0 : y0 + new_h, :]
    else:
        cropped = frame_bgr

    if cropped.shape[1] == CAM_W and cropped.shape[0] == CAM_H:
        return cropped
    return cv2.resize(cropped, (CAM_W, CAM_H), interpolation=cv2.INTER_LINEAR)


def check_pad_hit_norm(hand: Optional[HandData], notes: List[int]) -> Optional[int]:
    """Resolution-independent normalized pad hit test matching GPU HUD pads."""
    if hand is None or not notes:
        return None
    if not (hand.fingers_up[1] or hand.pinch_distance < 0.08):
        return None
    tip_x, tip_y = hand.landmarks_norm[8][0], hand.landmarks_norm[8][1]
    if not (PAD_X0 <= tip_x <= PAD_X1 and PAD_Y0 <= tip_y <= PAD_Y1):
        return None
    rel = (tip_x - PAD_X0) / (PAD_X1 - PAD_X0)
    idx = min(len(notes) - 1, max(0, int(rel * len(notes))))
    return notes[idx]


def rescale_mirror_chords(events: List[Dict], raw_len: float) -> tuple[List[Dict], float]:
    raw_len = max(1.0, raw_len)
    q_len = max(4.0, round(raw_len / 4.0) * 4.0)
    scale = q_len / raw_len
    rescaled = []
    for ev in events:
        sb = max(0.0, min(q_len - 0.1, ev["start_beat"] * scale))
        dur = max(0.25, ev["duration_beats"] * scale)
        dur = min(dur, max(0.1, q_len - sb))
        item = dict(ev)
        item["start_beat"] = sb
        item["duration_beats"] = dur
        rescaled.append(item)
    return rescaled, q_len


def run_worker():
    audio_host = os.environ.get("AUDIO_HOST", "127.0.0.1")
    audio_port = int(os.environ.get("AUDIO_PORT", "8765"))
    ctrl_port = int(os.environ.get("VISION_CTRL_PORT", "8766"))
    shm_path = os.environ.get("CAM_SHM_PATH", DEFAULT_SHM_PATH)

    print(f"[VisionWorker] Audio/UI UDP -> {audio_host}:{audio_port} | Ctrl <- 127.0.0.1:{ctrl_port}")
    print(f"[VisionWorker] Shared camera frame -> {shm_path} ({CAM_W}x{CAM_H} RGB)")

    audio = AudioEngineClient(host=audio_host, port=audio_port)
    shm = SharedCameraFrameWriter(shm_path)

    ctrl_sock = socket.socket(socket.AF_INET, socket.SOCK_DGRAM)
    ctrl_sock.setsockopt(socket.SOL_SOCKET, socket.SO_REUSEADDR, 1)
    if hasattr(socket, "SIO_UDP_CONNRESET"):
        try:
            ctrl_sock.ioctl(socket.SIO_UDP_CONNRESET, False)
        except OSError:
            pass
    ctrl_sock.bind(("127.0.0.1", ctrl_port))
    ctrl_sock.setblocking(False)

    tracker = HandTracker(max_hands=2, min_detection_conf=0.65, min_track_conf=0.55)
    classifier = MLPChordClassifier()
    chord_interp = ChordInterpreter(classifier)
    harmony_ai = HarmonyKeyDetector()
    rhythm_det = RhythmPulseDetector(initial_bpm=96.0)
    keyboard = HolographicVirtualKeyboard(scale_name=SCALE_NAMES[0])
    academy = MozziAcademySession()
    camera = ThreadedCamera(camera_index=0, width=CAM_W, height=CAM_H, fps=60)
    available_cameras = probe_available_cameras(active_index=None)

    screen = "MAIN_MENU"
    right_mode = "CHORD"
    free_play = False
    scale_idx = 0
    active_note: Optional[int] = None
    active_chord_key: Optional[tuple] = None
    last_chord_det: Optional[ChordDetection] = None
    camera_error: Optional[str] = None

    cutoff = 0.72
    pitch_bend = 0.0
    last_mod_time = 0.0
    last_ping_time = 0.0
    last_state_pub = 0.0
    last_cam_seq = -1
    cam_fps = 0.0
    prev_cam_time = time.monotonic()

    # Loop mirror for HarmonyKeyDetector & timeline labels
    local_loop_state = "idle"
    local_base_armed = False
    local_beat_accum = 0.0
    local_last_tick = time.monotonic()
    local_open_chord: Optional[Dict] = None
    loop_mirror_chords: List[Dict] = []
    detected_key = None

    # Calibration state
    cal_selected_cls = 1
    cal_orientation = "up"
    cal_recording = False
    cal_rec_count = 0
    cal_rec_target = 30
    cal_status = "Escolha uma classe e clique em GRAVAR AMOSTRAS."

    running = True

    def handle_sig(_signum, _frame):
        nonlocal running
        running = False

    signal.signal(signal.SIGINT, handle_sig)
    if hasattr(signal, "SIGTERM"):
        signal.signal(signal.SIGTERM, handle_sig)
    if hasattr(signal, "SIGBREAK"):
        signal.signal(signal.SIGBREAK, handle_sig)

    def ensure_camera(active: bool):
        nonlocal camera_error, last_cam_seq
        if active:
            if not camera.is_ready():
                ok = camera.start()
                camera_error = None if ok else camera.error_message()
                last_cam_seq = -1
        else:
            camera.stop()
            camera_error = None

    def release_live_outputs():
        nonlocal active_note, active_chord_key, last_chord_det
        if active_note is not None:
            audio.note_off(active_note)
            active_note = None
        if active_chord_key is not None:
            audio.chord_off()
            active_chord_key = None
        last_chord_det = None
        chord_interp.reset()

    def apply_scale_mode():
        if free_play:
            keyboard.set_custom_scale("Cromatica (Free Play)", CHROMATIC_NOTES, locked=False)
        elif detected_key is not None and detected_key.locked:
            keyboard.set_custom_scale(detected_key.key_name, detected_key.scale_notes, locked=True)
        else:
            keyboard.set_scale(SCALE_NAMES[scale_idx])

    def trigger_loop_toggle():
        nonlocal local_loop_state, local_base_armed, local_beat_accum, local_last_tick
        nonlocal local_open_chord, loop_mirror_chords, detected_key, right_mode

        audio.loop_toggle()
        now_t = time.monotonic()
        if local_loop_state == "idle":
            loop_mirror_chords = []
            local_open_chord = None
            local_beat_accum = 0.0
            local_last_tick = now_t
            local_loop_state = "recording_base"
            if active_chord_key is not None and last_chord_det is not None:
                local_base_armed = False
                local_open_chord = {
                    "start_beat": 0.0,
                    "duration_beats": 0.25,
                    "root_pc": last_chord_det.root_pc,
                    "is_minor": last_chord_det.is_minor,
                    "short_label": last_chord_det.short_label,
                }
            else:
                local_base_armed = True
        elif local_loop_state == "recording_base":
            if local_base_armed and not loop_mirror_chords and local_open_chord is None:
                local_loop_state = "idle"
                local_base_armed = False
                return
            if local_open_chord is not None:
                local_open_chord["duration_beats"] = max(0.15, local_beat_accum - local_open_chord["start_beat"])
                loop_mirror_chords.append(local_open_chord)
                local_open_chord = None
            if not loop_mirror_chords:
                local_loop_state = "idle"
                local_base_armed = False
                return
            loop_mirror_chords, _ = rescale_mirror_chords(loop_mirror_chords, local_beat_accum)
            local_loop_state = "playing"
            detected_key = harmony_ai.detect_from_events(loop_mirror_chords, locked=True)
            apply_scale_mode()
            release_live_outputs()
            right_mode = "MELODY"
        elif local_loop_state == "playing":
            local_loop_state = "overdubbing"
        elif local_loop_state == "overdubbing":
            local_loop_state = "playing"

    def trigger_loop_clear():
        nonlocal local_loop_state, local_base_armed, local_beat_accum, local_open_chord
        nonlocal loop_mirror_chords, detected_key, right_mode
        audio.loop_clear()
        local_loop_state = "idle"
        local_base_armed = False
        local_beat_accum = 0.0
        local_open_chord = None
        loop_mirror_chords = []
        detected_key = None
        apply_scale_mode()
        keyboard.set_active_chord_tones(set())
        right_mode = "CHORD"

    def process_control_commands():
        nonlocal screen, right_mode, free_play, scale_idx, running
        nonlocal cal_selected_cls, cal_orientation, cal_recording, cal_rec_count, cal_status
        nonlocal camera, available_cameras, camera_error, last_cam_seq
        while True:
            try:
                data, _ = ctrl_sock.recvfrom(4096)
            except BlockingIOError:
                break
            except ConnectionResetError:
                continue
            except OSError:
                break
            try:
                msg = json.loads(data.decode("utf-8"))
                cmd = msg.get("cmd", "")
                if cmd == "set_screen":
                    new_screen = str(msg.get("screen", "MAIN_MENU")).upper()
                    if new_screen != screen:
                        release_live_outputs()
                        cal_recording = False
                        screen = new_screen
                        if screen == "SETTINGS":
                            active_idx = camera.camera_index if camera.is_ready() else None
                            available_cameras = probe_available_cameras(active_index=active_idx)
                        ensure_camera(screen in ("STAGE", "CALIBRATION", "SETTINGS"))
                elif cmd == "set_camera":
                    new_idx = max(0, int(msg.get("index", 0)))
                    if new_idx != camera.camera_index:
                        was_active = screen in ("STAGE", "CALIBRATION", "SETTINGS")
                        camera.stop()
                        camera = ThreadedCamera(camera_index=new_idx, width=CAM_W, height=CAM_H, fps=60)
                        camera_error = None
                        last_cam_seq = -1
                        if was_active:
                            ensure_camera(True)
                        active_idx = camera.camera_index if camera.is_ready() else None
                        available_cameras = probe_available_cameras(active_index=active_idx)
                elif cmd == "refresh_cameras":
                    active_idx = camera.camera_index if camera.is_ready() else None
                    available_cameras = probe_available_cameras(active_index=active_idx)
                elif cmd == "set_right_mode":
                    m = str(msg.get("mode", "CHORD")).upper()
                    if m in ("CHORD", "MELODY") and m != right_mode:
                        release_live_outputs()
                        right_mode = m
                elif cmd == "set_free_play":
                    free_play = bool(msg.get("enabled", False))
                    apply_scale_mode()
                elif cmd == "cycle_scale":
                    if free_play:
                        free_play = False
                    if detected_key is None or not detected_key.locked:
                        scale_idx = (scale_idx + 1) % len(SCALE_NAMES)
                    apply_scale_mode()
                elif cmd == "loop_toggle":
                    trigger_loop_toggle()
                elif cmd == "loop_clear":
                    trigger_loop_clear()
                elif cmd == "training_toggle":
                    if academy.active:
                        academy.stop()
                    else:
                        release_live_outputs()
                        right_mode = "CHORD"
                        academy.start_lesson("song_pop")
                        rhythm_det.bpm = float(academy.lesson.bpm)
                        audio.modulate(bpm=float(academy.lesson.bpm))
                elif cmd == "training_start":
                    release_live_outputs()
                    right_mode = "CHORD"
                    lesson_id = str(msg.get("lesson_id", "")).strip()
                    if not lesson_id:
                        idx = int(msg.get("song_idx", 0))
                        fallback_songs = ["song_pop", "song_groove", "song_jazz", "song_epic"]
                        lesson_id = fallback_songs[idx % len(fallback_songs)]
                    academy.start_lesson(lesson_id)
                    rhythm_det.bpm = float(academy.lesson.bpm)
                    audio.modulate(bpm=float(academy.lesson.bpm))
                elif cmd == "training_next":
                    release_live_outputs()
                    right_mode = "CHORD"
                    academy.start_next_lesson()
                    rhythm_det.bpm = float(academy.lesson.bpm)
                    audio.modulate(bpm=float(academy.lesson.bpm))
                elif cmd == "training_stop":
                    academy.stop()
                elif cmd == "cal_select":
                    cal_selected_cls = int(msg.get("cls", 1)) % len(SHAPE_CLASSES)
                    cal_recording = False
                    cal_status = f"Classe {SHAPE_CLASSES[cal_selected_cls]} selecionada."
                elif cmd == "cal_orient":
                    orient = str(msg.get("orient", "up")).lower()
                    if orient in ("up", "down", "right", "left"):
                        cal_orientation = orient
                        cal_recording = False
                        orient_labels = {
                            "up": "CIMA (Maior)",
                            "down": "BAIXO (Menor)",
                            "right": "DIREITA (#)",
                            "left": "ESQUERDA (b)",
                        }
                        cal_status = f"Orientacao {orient_labels[orient]} selecionada."
                elif cmd == "cal_record":
                    cal_recording = True
                    cal_rec_count = 0
                    orient_hint = "" if cal_selected_cls == 0 else f" ({cal_orientation.upper()})"
                    cal_status = f"Mostre '{SHAPE_CLASSES[cal_selected_cls]}{orient_hint}' para a camera..."
                elif cmd == "cal_train":
                    cal_recording = False
                    acc = classifier.retrain_from_user_samples()
                    cal_status = f"MLP retreinada! Acuracia: {acc * 100:.1f}%"
                elif cmd == "cal_reset":
                    cal_recording = False
                    acc = classifier.reset_to_default_model()
                    cal_status = f"Modelo padrao restaurado ({acc * 100:.1f}%)."
                elif cmd == "shutdown":
                    running = False
            except Exception as exc:
                print(f"[VisionWorker] Erro comando controle: {exc}")

    def build_vision_packet(
        now: float,
        hands: List[HandData],
        right_hand: Optional[HandData],
    ) -> dict:
        hand_items = []
        for h in hands:
            hand_items.append({
                "is_right": h is right_hand,
                "landmarks": [[round(float(p[0]), 4), round(float(p[1]), 4)] for p in h.landmarks_norm],
                "openness": round(float(h.openness), 3),
                "pinch": round(float(h.pinch_distance), 3),
            })

        chord_det_dict = None
        if last_chord_det is not None:
            chord_det_dict = {
                "shape_name": last_chord_det.shape_name,
                "chord_label": last_chord_det.chord_label,
                "short_label": last_chord_det.short_label,
                "confidence": round(float(last_chord_det.confidence), 3),
                "arrow_dir": last_chord_det.arrow_dir,
                "root_pc": last_chord_det.root_pc,
                "is_minor": bool(last_chord_det.is_minor),
            }

        det_key_dict = None
        if detected_key is not None:
            det_key_dict = {
                "key_name": detected_key.key_name,
                "short_key": detected_key.short_key,
                "confidence": round(float(detected_key.confidence), 3),
                "locked": bool(detected_key.locked and not free_play),
            }

        training_dict = academy.to_telemetry(now)

        cal_counts = classifier.user_sample_counts()
        if isinstance(cal_counts, dict):
            sample_counts_out = [int(cal_counts.get(i, 0)) for i in range(len(SHAPE_CLASSES))]
        else:
            sample_counts_out = [
                int(cal_counts[i]) if i < len(cal_counts) else 0
                for i in range(len(SHAPE_CLASSES))
            ]
        calibration_dict = {
            "selected_cls": int(cal_selected_cls),
            "selected_orient": cal_orientation,
            "recording": bool(cal_recording),
            "rec_count": int(cal_rec_count),
            "rec_target": int(cal_rec_target),
            "status": cal_status,
            "val_accuracy": round(float(classifier.val_accuracy), 4),
            "sample_counts": sample_counts_out,
        }

        mirror_out = [
            {
                "start_beat": round(float(ev["start_beat"]), 3),
                "duration_beats": round(float(ev["duration_beats"]), 3),
                "short_label": str(ev.get("short_label", "?")),
            }
            for ev in loop_mirror_chords
        ]

        return {
            "cam_fps": round(float(cam_fps), 1),
            "camera_ready": bool(camera.is_ready()),
            "camera_error": camera_error,
            "camera_index": int(camera.camera_index),
            "available_cameras": available_cameras,
            "hands": hand_items,
            "right_mode": right_mode,
            "free_play": bool(free_play),
            "scale_name": keyboard.scale_name,
            "scale_notes": [int(n) for n in keyboard.notes],
            "scale_labels": [get_note_name(n) for n in keyboard.notes],
            "active_note": int(active_note) if active_note is not None else None,
            "active_chord_tones": sorted(int(pc) for pc in keyboard.chord_tone_pcs),
            "chord_det": chord_det_dict,
            "detected_key": det_key_dict,
            "pulse_glow": round(float(rhythm_det.get_pulse_glow(now)), 3),
            "training": training_dict,
            "calibration": calibration_dict,
            "mirror_chords": mirror_out,
        }

    try:
        hands: List[HandData] = []
        right_hand: Optional[HandData] = None

        while running:
            now = time.monotonic()
            process_control_commands()

            if now - last_ping_time >= 0.25:
                audio.ping()
                last_ping_time = now
            engine_state = audio.poll_status()

            e_root = int(engine_state.get("active_chord_root", 255))
            e_qual = int(engine_state.get("active_chord_quality", 0))
            if 0 <= e_root <= 11:
                keyboard.set_active_chord_tones(chord_tones_for(e_root, e_qual == 1))
            elif last_chord_det is not None and last_chord_det.root_pc is not None:
                keyboard.set_active_chord_tones(chord_tones_for(last_chord_det.root_pc, last_chord_det.is_minor))
            else:
                keyboard.set_active_chord_tones(set())

            if screen in ("STAGE", "CALIBRATION", "SETTINGS"):
                ret, raw_frame, seq = camera.read_latest() if camera.is_ready() else (False, None, last_cam_seq)
                if ret and raw_frame is not None and seq != last_cam_seq:
                    last_cam_seq = seq
                    dt_cam = max(now - prev_cam_time, 1e-4)
                    cam_fps = 0.85 * cam_fps + 0.15 * (1.0 / dt_cam)
                    prev_cam_time = now

                    flipped = cv2.flip(raw_frame, 1)
                    norm_bgr = normalize_to_16_9(flipped)
                    # Publish RGB straight to GPU shared memory
                    rgb_frame = cv2.cvtColor(norm_bgr, cv2.COLOR_BGR2RGB)
                    shm.publish_rgb(rgb_frame)

                    if screen == "SETTINGS":
                        hands = []
                        right_hand = None
                    else:
                        hands, _ = tracker.process_frame(norm_bgr, target_w=CAM_W, target_h=CAM_H)

                    if screen == "SETTINGS":
                        pass
                    elif screen == "CALIBRATION":
                        right_hand = max(hands, key=lambda h_item: h_item.center[0]) if hands else None
                        last_chord_det = chord_interp.update(right_hand) if right_hand is not None else None
                        if cal_recording and right_hand is not None:
                            classifier.record_user_sample(cal_selected_cls, right_hand.landmarks_norm)
                            cal_rec_count += 1
                            if cal_selected_cls != 0 and last_chord_det is not None and last_chord_det.orientation != cal_orientation:
                                orient_pt = {
                                    "up": "CIMA (Maior)",
                                    "down": "BAIXO (Menor)",
                                    "right": "DIREITA (#)",
                                    "left": "ESQUERDA (b)",
                                }.get(cal_orientation, cal_orientation)
                                cal_status = f"Gravando ({cal_rec_count}/{cal_rec_target}) - aponte a mao para {orient_pt}"
                            if cal_rec_count >= cal_rec_target:
                                cal_recording = False
                                cal_status = f"{cal_rec_target} amostras salvas p/ {SHAPE_CLASSES[cal_selected_cls]}. Clique TREINAR."
                    else:
                        # STAGE
                        academy.tick(now)
                        if local_loop_state == "recording_base" and not local_base_armed:
                            local_beat_accum += (now - local_last_tick) * (rhythm_det.bpm / 60.0)
                        local_last_tick = now

                        right_hand = None
                        left_hand = None
                        for hand in hands:
                            if hand.label == "Left":
                                right_hand = hand
                            else:
                                left_hand = hand

                        if len(hands) == 1:
                            h_only = hands[0]
                            if right_mode == "MELODY" and check_pad_hit_norm(h_only, keyboard.notes) is not None:
                                right_hand = h_only
                                left_hand = None
                            elif h_only.landmarks_norm[9][0] >= 0.42:
                                right_hand = h_only
                                left_hand = None
                            else:
                                left_hand = h_only
                                right_hand = None

                        if right_mode == "CHORD":
                            if active_note is not None:
                                audio.note_off(active_note)
                                active_note = None

                            det = chord_interp.update(right_hand)
                            last_chord_det = det
                            new_key = (det.root_pc, det.is_minor) if (det is not None and det.root_pc is not None) else None

                            if new_key != active_chord_key:
                                if active_chord_key is not None:
                                    audio.chord_off()
                                    if local_loop_state == "recording_base" and not local_base_armed and local_open_chord is not None:
                                        local_open_chord["duration_beats"] = max(0.15, local_beat_accum - local_open_chord["start_beat"])
                                        loop_mirror_chords.append(local_open_chord)
                                        local_open_chord = None
                                if new_key is not None and det is not None:
                                    audio.chord_on(det.root_pc, det.is_minor, det.midi_notes, velocity=0.85)
                                    if local_loop_state == "recording_base":
                                        if local_base_armed:
                                            local_base_armed = False
                                            local_beat_accum = 0.0
                                        local_open_chord = {
                                            "start_beat": local_beat_accum,
                                            "duration_beats": 0.25,
                                            "root_pc": det.root_pc,
                                            "is_minor": det.is_minor,
                                            "short_label": det.short_label,
                                        }
                                active_chord_key = new_key
                        else:
                            if active_chord_key is not None:
                                audio.chord_off()
                                active_chord_key = None
                            last_chord_det = None

                            hit_note = check_pad_hit_norm(right_hand, keyboard.notes)
                            if hit_note != active_note:
                                if active_note is not None:
                                    audio.note_off(active_note)
                                if hit_note is not None and right_hand is not None:
                                    vel = keyboard.compute_strike_velocity(right_hand)
                                    audio.note_on(hit_note, velocity=vel)
                                active_note = hit_note

                        # Left Hand: Cutoff (openness) + Pitch Bend (vertical w/ deadzone) + Tap-Tempo Pulse
                        left_pulsed = False
                        left_cutoff_obs: Optional[float] = None
                        if left_hand is not None:
                            cutoff = float(np.clip(left_hand.openness, 0.05, 1.0))
                            left_cutoff_obs = cutoff
                            norm_y = left_hand.landmarks_norm[9][1]
                            raw_pb = (0.5 - norm_y) * 4.0
                            if abs(raw_pb) < 0.32:
                                pitch_bend = 0.0
                            else:
                                pitch_bend = float(np.clip(raw_pb, -2.0, 2.0))

                            pulsed, pulse_vel, bpm_updated, cur_bpm = rhythm_det.update(left_hand.palm_vy, now=now)
                            left_pulsed = pulsed
                            if pulsed:
                                audio.pulse(velocity=pulse_vel)
                            if bpm_updated:
                                audio.modulate(bpm=cur_bpm)

                            if now - last_mod_time > 0.018:
                                audio.modulate(cutoff=cutoff, pitch_bend=pitch_bend, bpm=rhythm_det.bpm)
                                last_mod_time = now
                        else:
                            rhythm_det.update(None, now=now)
                            if abs(pitch_bend) > 0.05:
                                pitch_bend *= 0.75
                                audio.modulate(pitch_bend=pitch_bend)

                        if academy.active:
                            academy.observe(
                                chord_det=last_chord_det if right_mode == "CHORD" else None,
                                left_cutoff=left_cutoff_obs,
                                left_pulsed=left_pulsed,
                                now=now,
                            )

                    audio.send_vision_state(build_vision_packet(now, hands, right_hand))
                    last_state_pub = now
                else:
                    # Publish heartbeat/state even if camera is offline or waiting for next frame
                    if now - last_state_pub >= 0.12:
                        academy.tick(now)
                        audio.send_vision_state(build_vision_packet(now, [], None))
                        last_state_pub = now
                    time.sleep(0.004)
            else:
                # Menu / How To Play: camera OFF, send lightweight heartbeat at 10 Hz
                hands = []
                right_hand = None
                if now - last_state_pub >= 0.10:
                    audio.send_vision_state(build_vision_packet(now, [], None))
                    last_state_pub = now
                time.sleep(0.02)
    finally:
        release_live_outputs()
        camera.stop()
        shm.close()
        ctrl_sock.close()
        audio.close()
        print("[VisionWorker] Encerrado.")


if __name__ == "__main__":
    run_worker()
