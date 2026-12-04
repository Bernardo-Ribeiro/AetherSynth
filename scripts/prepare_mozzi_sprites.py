"""
Prepare transparent 512x512 RGBA game sprites from 1024x1024 solid-background Mozzi renders.
Preserves white wig highlights and glowing cyan baton aura with zero grey fringe on dark UIs.
"""
import glob
import os
import sys

import cv2
import numpy as np
from PIL import Image

PROJECT_DIR = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
SRC_DIR = os.path.join(PROJECT_DIR, "assets", "mozzi")
OUT_DIR = os.path.join(SRC_DIR, "sprites")
OUT_SIZE = 512


def fit_bg_plane(rgb_f: np.ndarray) -> np.ndarray:
    """Fit a smooth linear plane to the 4 outer image borders to model any subtle studio gradient."""
    h, w, _ = rgb_f.shape
    border = 14
    ys, xs = np.mgrid[0:h, 0:w]
    mask = (ys < border) | (ys >= h - border) | (xs < border) | (xs >= w - border)
    bx = xs[mask].astype(np.float32) / w
    by = ys[mask].astype(np.float32) / h
    A = np.stack([np.ones_like(bx), bx, by], axis=1)

    bg_plane = np.zeros_like(rgb_f)
    gx = (xs.astype(np.float32) / w)
    gy = (ys.astype(np.float32) / h)
    for c in range(3):
        vals = rgb_f[:, :, c][mask]
        coef, _, _, _ = np.linalg.lstsq(A, vals, rcond=None)
        bg_plane[:, :, c] = coef[0] + coef[1] * gx + coef[2] * gy
    return bg_plane


def remove_background_clean(img_rgba_or_rgb: Image.Image) -> Image.Image:
    rgb = np.asarray(img_rgba_or_rgb.convert("RGB"), dtype=np.uint8)
    h, w, _ = rgb.shape
    rgb_f = rgb.astype(np.float32)
    bg_f = fit_bg_plane(rgb_f)

    # Color distance in RGB + chroma boost (protects glowing cyan baton!)
    diff = rgb_f - bg_f
    dist_rgb = np.linalg.norm(diff, axis=2)

    # True cyan baton glow has BOTH strong Green-over-Red AND Blue-over-Red excess.
    # (Cool blue-grey rim highlights on Mozzi's white wig have B > R but G ~= R, so min(G-R, B-R) stays ~0!)
    bg_cyan = np.minimum(bg_f[:, :, 1] - bg_f[:, :, 0], bg_f[:, :, 2] - bg_f[:, :, 0])
    px_cyan = np.minimum(rgb_f[:, :, 1] - rgb_f[:, :, 0], rgb_f[:, :, 2] - rgb_f[:, :, 0])
    cyan_excess = np.clip(px_cyan - bg_cyan, 0.0, 140.0)
    # Only include strong baton core in solid mask; keep outer halo soft & translucent!
    score = dist_rgb + np.clip(cyan_excess - 22.0, 0.0, 45.0) * 0.55

    # Step 1: Edge-barrier flood-fill from image perimeter.
    # Because Mozzi's wig is white/light-grey on a light-grey studio backdrop, color-only models
    # like GrabCut mistake bright wig rim highlights for background. A flat studio backdrop has
    # tiny color delta from the fitted plane AND tiny spatial gradient, whereas the wig contour
    # always has a crisp gradient ridge that stops the flood-fill cleanly at the true edge.
    gray = cv2.cvtColor(rgb, cv2.COLOR_RGB2GRAY).astype(np.float32)
    gx_s = cv2.Sobel(gray, cv2.CV_32F, 1, 0, ksize=3)
    gy_s = cv2.Sobel(gray, cv2.CV_32F, 0, 1, ksize=3)
    grad = np.hypot(gx_s, gy_s)

    bg_candidate = ((score < 11.5) & (grad < 15.0)).astype(np.uint8)
    num_labels, labels = cv2.connectedComponents(bg_candidate, connectivity=4)
    border_labels = set()
    border_labels.update(np.unique(labels[0, :]).tolist())
    border_labels.update(np.unique(labels[-1, :]).tolist())
    border_labels.update(np.unique(labels[:, 0]).tolist())
    border_labels.update(np.unique(labels[:, -1]).tolist())
    border_labels.discard(0)

    ext_bg = np.isin(labels, list(border_labels))

    # Expand ext_bg by 1-2px into immediate low-delta anti-aliased fringe pixels adjacent to ext_bg
    # without ever crossing high-contrast edges (keeps wig 100% intact, kills grey border fringe).
    for thresh_s, thresh_g in [(16.0, 28.0), (20.0, 40.0)]:
        ring = cv2.dilate(ext_bg.astype(np.uint8), np.ones((3, 3), np.uint8)) > 0
        ext_bg = ext_bg | (ring & (score < thresh_s) & (grad < thresh_g))

    alpha_full = (~ext_bg).astype(np.float32)

    # Fill any small enclosed interior holes (< 1500 px) while preserving gaps between arms/legs
    hard_bin = (alpha_full > 0.5).astype(np.uint8)
    inv_hard = 1 - hard_bin
    n_bg, bg_lbl = cv2.connectedComponents(inv_hard, connectivity=4)
    outer_bg_lbls = set()
    outer_bg_lbls.update(np.unique(bg_lbl[0, :]).tolist())
    outer_bg_lbls.update(np.unique(bg_lbl[-1, :]).tolist())
    outer_bg_lbls.update(np.unique(bg_lbl[:, 0]).tolist())
    outer_bg_lbls.update(np.unique(bg_lbl[:, -1]).tolist())
    outer_bg_lbls.discard(0)
    interior_holes = (inv_hard > 0) & (~np.isin(bg_lbl, list(outer_bg_lbls)))
    if np.any(interior_holes):
        nh, h_lbl, h_stats, _ = cv2.connectedComponentsWithStats(interior_holes.astype(np.uint8), connectivity=8)
        for idx in range(1, nh):
            if h_stats[idx, cv2.CC_STAT_AREA] < 1500:
                alpha_full[h_lbl == idx] = 1.0

    # Remove any isolated tiny specks disconnected from main character
    hard = (alpha_full > 0.5).astype(np.uint8)
    n_cc, cc_labels, stats, _ = cv2.connectedComponentsWithStats(hard, connectivity=8)
    if n_cc > 1:
        keep = np.zeros((h, w), dtype=bool)
        for idx in range(1, n_cc):
            if stats[idx, cv2.CC_STAT_AREA] >= 150:
                keep |= (cc_labels == idx)
        alpha_full = np.where(keep, alpha_full, 0.0)

    # Slight 1px inward choke + smooth Gaussian anti-aliasing for crisp dark-UI compositing
    alpha_eroded = cv2.erode(alpha_full, cv2.getStructuringElement(cv2.MORPH_ELLIPSE, (3, 3)))
    alpha_smooth = cv2.GaussianBlur(alpha_eroded, (3, 3), 0.75)

    # Exact physical soft alpha for bright cyan baton & its luminous aura (zero jagged halo!)
    # Requires true cyan (both high G and high B over R), so cool blue-grey wig curls stay 100% solid.
    is_baton_region = (rgb_f[:, :, 1] > 192.0) & (rgb_f[:, :, 2] > 205.0) & (cyan_excess > 12.0)
    is_baton_core = (rgb_f[:, :, 2] > 232.0) & (rgb_f[:, :, 1] > 224.0) & (cyan_excess > 20.0)
    baton_soft_alpha = np.clip(np.power(np.clip((cyan_excess - 12.0) / 44.0, 0.0, 1.0), 1.65) * 0.85, 0.0, 0.85)
    baton_soft_alpha = np.where(is_baton_core, 1.0, baton_soft_alpha)
    baton_soft_alpha = cv2.GaussianBlur(baton_soft_alpha.astype(np.float32), (3, 3), 0.8)

    # Blend smooth physical baton aura without ever punching holes into solid cyan rim-lit wig/coat
    alpha = np.where(is_baton_region, np.maximum(alpha_smooth, baton_soft_alpha), alpha_smooth)
    alpha = np.clip(alpha, 0.0, 1.0)

    # Background color decontamination on semi-transparent border pixels
    decontam = rgb_f.copy()
    edge = (alpha > 0.03) & (alpha < 0.97)
    a_safe = np.maximum(alpha[edge, None], 0.18)
    fg_est = (rgb_f[edge] - (1.0 - alpha[edge, None]) * bg_f[edge]) / a_safe
    decontam[edge] = np.clip(0.75 * fg_est + 0.25 * rgb_f[edge], 0.0, 255.0)
    # Pure luminous electric cyan on the outer semi-transparent baton glow pixels
    glow_only = is_baton_region & (~is_baton_core) & (alpha > 0.02) & (alpha < 0.85)
    decontam[glow_only] = np.stack([
        np.full(np.sum(glow_only), 45.0),
        np.full(np.sum(glow_only), 232.0),
        np.full(np.sum(glow_only), 255.0),
    ], axis=1)

    rgba = np.dstack([
        np.clip(decontam, 0, 255).astype(np.uint8),
        np.clip(alpha * 255.0, 0, 255).astype(np.uint8),
    ])

    # Normalize framing: fit full sprite cleanly into 512x512 with consistent bottom baseline
    ys_fg, xs_fg = np.where(rgba[:, :, 3] > 28)
    if len(xs_fg) == 0:
        return Image.fromarray(rgba, mode="RGBA").resize((OUT_SIZE, OUT_SIZE), Image.Resampling.LANCZOS)

    x0, x1 = int(xs_fg.min()), int(xs_fg.max()) + 1
    y0, y1 = int(ys_fg.min()), int(ys_fg.max()) + 1
    cropped = Image.fromarray(rgba[y0:y1, x0:x1], mode="RGBA")
    cw, ch = cropped.size

    # Keep ~8% margin top/sides and ~4% bottom so feet align cleanly on holographic pedestal
    max_w = int(OUT_SIZE * 0.88)
    max_h = int(OUT_SIZE * 0.88)
    ratio = min(max_w / cw, max_h / ch)
    nw, nh = max(1, int(round(cw * ratio))), max(1, int(round(ch * ratio)))
    resized = cropped.resize((nw, nh), Image.Resampling.LANCZOS)

    canvas = Image.new("RGBA", (OUT_SIZE, OUT_SIZE), (0, 0, 0, 0))
    px = (OUT_SIZE - nw) // 2
    py = OUT_SIZE - nh - int(OUT_SIZE * 0.05)
    canvas.paste(resized, (px, py), resized)
    return canvas


def main():
    os.makedirs(OUT_DIR, exist_ok=True)
    paths = sorted(glob.glob(os.path.join(SRC_DIR, "*.png")))
    if not paths:
        print("Nenhum PNG encontrado em", SRC_DIR)
        sys.exit(1)

    for p in paths:
        name = os.path.basename(p)
        im = Image.open(p)
        out = remove_background_clean(im)
        out_path = os.path.join(OUT_DIR, name)
        out.save(out_path, "PNG", optimize=True)
        sz_kb = os.path.getsize(out_path) / 1024.0
        print(f"[OK] {name:16s} -> sprites/{name} ({OUT_SIZE}x{OUT_SIZE} RGBA, {sz_kb:.1f} KB)")

    # Optional preview contact sheet over #04070B J.A.R.V.I.S. dark background if requested
    if len(sys.argv) > 1 and sys.argv[1] == "--preview":
        preview_path = sys.argv[2]
        out_files = sorted(glob.glob(os.path.join(OUT_DIR, "*.png")))
        cols = 3
        rows = (len(out_files) + cols - 1) // cols
        cell = 300
        sheet = Image.new("RGBA", (cols * cell, rows * cell), (4, 7, 11, 255))
        for idx, fp in enumerate(out_files):
            r, c = divmod(idx, cols)
            sp = Image.open(fp).resize((cell, cell), Image.Resampling.LANCZOS)
            sheet.alpha_composite(sp, (c * cell, r * cell))
        sheet.convert("RGB").save(preview_path, "PNG")
        print(f"[PREVIEW] Saved dark-bg contact sheet -> {preview_path}")


if __name__ == "__main__":
    main()
