# UPSTREAM_LOCAL_COMPARISON.md

- **Common Base:** `2550b78` (Upstream `v1.0.8` = Local `7dcb63f`)
- **Upstream Target:** `485b065` (`v1.2.0`) — 103 files changed
- **Local Target:** `7ffad15` + working tree — 42 files changed

| Nhóm | Số file | Phân loại | Kế hoạch hợp nhất |
|---|---:|---|---|
| Upstream-only (`v1.1.0`, `v1.1.1`, `v1.2.0`: Start folders, Bluetooth battery, Diagnostics, Signed MSI updates, QR/OCR & DPAPI clipboard, GPU widget, Win+X/search) | 69 | TYPE A–E | Lấy trực tiếp từ `485b065` (`upstream/main`) |
| Local-only (TaskbarCreated retry, TSF/Telex `keyboard.rs`, `power.rs`, `9router.png`, `AUDIT_REPORT.md`, `TASK_MANAGER_IMPLEMENTATION_REPORT.md`) | 8 | TYPE F–G | Giữ nguyên 100% |
| Overlapping (`Cargo.toml`, `README.md`, `config.rs`, `vi.txt`/`pl.txt`, `stats.rs`, `clipboard.rs`, `keys.rs`, `notify.rs`, `wins.rs`, `app.rs`, `acts.rs`, `input.rs`, `state.rs`, `widgets.rs`, `views/*`, ...) | 34 | TYPE G–H | 3-way merge (`2550b78` -> `ours` + `485b065`), ưu tiên giữ nguyên tính năng custom + tích hợp đầy đủ tính năng upstream 1.2.0 |
