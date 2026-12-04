import json
import os
import socket
import struct
import subprocess
import sys
import tempfile
import time
import unittest

import numpy as np

VISION_DIR = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
PROJECT_DIR = os.path.dirname(VISION_DIR)
if VISION_DIR not in sys.path:
    sys.path.insert(0, VISION_DIR)

from tracker import HandData
from udp_client import AudioEngineClient
from vision_worker import (
    CAM_H,
    CAM_W,
    FRAME_BYTES,
    HEADER_SIZE,
    SHM_MAGIC,
    SharedCameraFrameWriter,
    check_pad_hit_norm,
    normalize_to_16_9,
)


class TestVisionWorkerAndStereoEngine(unittest.TestCase):
    def test_normalize_to_16_9_preserves_aspect_without_stretching(self):
        # 4:3 frame (640x480) center-crops cleanly to 640x360
        src_4_3 = np.zeros((480, 640, 3), dtype=np.uint8)
        src_4_3[240, 320] = [10, 20, 30]
        out = normalize_to_16_9(src_4_3)
        self.assertEqual(out.shape, (CAM_H, CAM_W, 3))
        self.assertEqual(tuple(out[180, 320]), (10, 20, 30))

        # 1080p frame scales cleanly to 640x360
        src_1080 = np.full((1080, 1920, 3), 128, dtype=np.uint8)
        out2 = normalize_to_16_9(src_1080)
        self.assertEqual(out2.shape, (CAM_H, CAM_W, 3))

    def test_shared_memory_double_buffer_header_and_payload(self):
        with tempfile.TemporaryDirectory() as d:
            shm_path = os.path.join(d, "cam_test.shm")
            writer = SharedCameraFrameWriter(shm_path)
            try:
                frame1 = np.full((CAM_H, CAM_W, 3), 42, dtype=np.uint8)
                writer.publish_rgb(frame1)

                with open(shm_path, "rb") as f:
                    hdr = f.read(HEADER_SIZE)
                    magic, w, h, seq = struct.unpack("<IIII", hdr)
                    self.assertEqual(magic, SHM_MAGIC)
                    self.assertEqual((w, h), (CAM_W, CAM_H))
                    self.assertEqual(seq, 1)
                    slot = seq & 1
                    f.seek(HEADER_SIZE + slot * FRAME_BYTES)
                    payload = f.read(16)
                    self.assertEqual(payload, bytes([42] * 16))
            finally:
                writer.close()

    def test_normalized_pad_hit_matches_gpu_hud_coordinates(self):
        notes = [60, 62, 64, 65, 67, 69, 71, 72]
        lms = [(0.5, 0.5, 0.0)] * 21
        lms[8] = (0.08, 0.12, 0.0)  # Inside first pad (PAD_X0=0.04..0.96, PAD_Y0=0.04..0.24)
        hand = HandData(
            label="Left",
            landmarks_norm=lms,
            landmarks_px=[(50, 40)] * 21,
            fingers_up=[False, True, False, False, False],
            openness=0.5,
            center=(320, 180),
            pinch_distance=0.2,
            tilt_angle=0.0,
        )
        self.assertEqual(check_pad_hit_norm(hand, notes), 60)

        lms[8] = (0.90, 0.12, 0.0)  # Last pad
        hand.landmarks_norm = lms
        self.assertEqual(check_pad_hit_norm(hand, notes), 72)

        lms[8] = (0.50, 0.55, 0.0)  # Below pad strip
        hand.landmarks_norm = lms
        self.assertIsNone(check_pad_hit_norm(hand, notes))

    def test_rust_multi_instrument_and_vision_state_udp(self):
        bin_name = "audio_engine.exe" if sys.platform == "win32" else "audio_engine"
        rust_bin = os.path.join(PROJECT_DIR, "audio_engine", "target", "release", bin_name)
        if not os.path.exists(rust_bin):
            self.skipTest("Rust release binary nao compilado ainda")

        port = 18775
        env = os.environ.copy()
        env["HEADLESS_AUDIO"] = "1"
        env["AUDIO_BIND_ADDR"] = f"127.0.0.1:{port}"
        proc = subprocess.Popen([rust_bin], env=env, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
        client = AudioEngineClient(host="127.0.0.1", port=port)
        try:
            online = False
            for _ in range(100):
                client.ping()
                time.sleep(0.05)
                if client.is_online(timeout=2.0):
                    online = True
                    break
            self.assertTrue(online)

            # Switch instruments & modulate morph/reverb/delay + send vision_state packet
            client.set_instrument("chord", "ambient_pad")
            client.set_instrument("live", "electric_piano")
            client.modulate(cutoff=0.65, morph=0.4, reverb_mix=0.35, delay_mix=0.25, bpm=118.0)
            client.note_on(64, 0.9)
            client.send_vision_state({
                "cam_fps": 59.8,
                "camera_ready": True,
                "right_mode": "MELODY",
                "free_play": True,
                "scale_name": "Cromatica",
                "scale_notes": [60, 62, 64],
                "scale_labels": ["Do4", "Re4", "Mi4"],
            })
            time.sleep(0.1)
            client.note_off(64)
            st = {}
            for _ in range(10):
                client.ping()
                time.sleep(0.05)
                st = client.poll_status()
                if abs(float(st.get("bpm", 0.0)) - 118.0) <= 1.0:
                    break
            self.assertAlmostEqual(float(st.get("bpm", 0.0)), 118.0, delta=1.0)
        finally:
            client.close()
            proc.terminate()
            try:
                proc.wait(timeout=3)
            except subprocess.TimeoutExpired:
                proc.kill()
                proc.wait(timeout=3)

    def test_vision_worker_starts_and_streams_heartbeat_without_camera(self):
        # Launch vision_worker in MAIN_MENU (camera standby) with isolated ports & SHM
        worker_script = os.path.join(VISION_DIR, "vision_worker.py")
        sock = socket.socket(socket.AF_INET, socket.SOCK_DGRAM)
        if hasattr(socket, "SIO_UDP_CONNRESET"):
            try:
                sock.ioctl(socket.SIO_UDP_CONNRESET, False)
            except OSError:
                pass
        sock.bind(("127.0.0.1", 0))
        udp_port = sock.getsockname()[1]
        ctrl_sock = socket.socket(socket.AF_INET, socket.SOCK_DGRAM)
        ctrl_sock.bind(("127.0.0.1", 0))
        ctrl_port = ctrl_sock.getsockname()[1]
        ctrl_sock.close()

        with tempfile.TemporaryDirectory() as d:
            env = os.environ.copy()
            env["AUDIO_PORT"] = str(udp_port)
            env["VISION_CTRL_PORT"] = str(ctrl_port)
            env["CAM_SHM_PATH"] = os.path.join(d, "test_worker.shm")

            proc = subprocess.Popen(
                [sys.executable, worker_script],
                env=env,
                stdout=subprocess.PIPE,
                stderr=subprocess.PIPE,
            )
            try:
                sock.settimeout(0.5)
                received = None
                # Cold CI startup (especially Windows) may need time to import OpenCV/MediaPipe
                # and train the default MLP weights on first launch.
                deadline = time.monotonic() + 30.0
                while time.monotonic() < deadline:
                    if proc.poll() is not None:
                        out, err = proc.communicate(timeout=2)
                        self.fail(
                            f"vision_worker crashed early ({proc.returncode}): "
                            f"{err.decode(errors='replace')} | stdout: {out.decode(errors='replace')}"
                        )
                    try:
                        data, _ = sock.recvfrom(65536)
                        pkt = json.loads(data.decode("utf-8"))
                        if pkt.get("type") == "vision_state":
                            received = pkt
                            break
                    except (socket.timeout, ConnectionResetError):
                        continue
                self.assertIsNotNone(received, "Did not receive vision_state heartbeat without camera")
                self.assertIn("calibration", received)
                self.assertEqual(len(received["calibration"]["sample_counts"]), 8)
            finally:
                # Ask worker to exit gracefully so Windows closes the mmap before TemporaryDirectory cleanup
                try:
                    sock.sendto(b'{"cmd":"shutdown"}', ("127.0.0.1", ctrl_port))
                except OSError:
                    pass
                sock.close()
                if proc.poll() is None:
                    try:
                        proc.wait(timeout=3)
                    except subprocess.TimeoutExpired:
                        proc.terminate()
                        try:
                            proc.wait(timeout=3)
                        except subprocess.TimeoutExpired:
                            proc.kill()
                            proc.wait(timeout=3)
                if proc.stdout is not None:
                    proc.stdout.close()
                if proc.stderr is not None:
                    proc.stderr.close()


if __name__ == "__main__":
    unittest.main()
