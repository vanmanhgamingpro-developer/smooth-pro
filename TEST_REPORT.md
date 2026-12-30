# TEST_REPORT.md

**Thời điểm kiểm thử:** 2026-12-30  
**Phiên bản:** `Smooth Pro 1.2.2` (hợp nhất upstream `799380e` + toàn bộ tính năng custom trên nền `6b557e8`)  
**Toolchain:** `rustc 1.101.0 (4fe83d837 2026-12-22)`, `cargo 1.101.0 (6b5fa4792 2026-12-16)`

| Lệnh kiểm thử | Kết quả | Chi tiết |
|---|---|---|
| `git diff --check` | **PASS** | Không còn conflict marker hoặc lỗi khoảng trắng |
| `cargo fmt --all -- --check` | **PASS** | Toàn bộ workspace đúng chuẩn `rustfmt` |
| `cargo check --workspace --all-targets --all-features --locked` | **PASS** | Biên dịch kiểm tra toàn bộ workspace thành công |
| `cargo clippy --workspace --all-targets --all-features --locked -- -D warnings` | **PASS** | 0 lỗi, 0 cảnh báo |
| `cargo test --workspace --all-features --locked` | **PASS** | `smooth-compose`: 2 passed; `smooth-core`: 233 + 6 = 239 passed; `smooth-motion`: 6 passed; `smooth-platform`: 54 passed (3 ignored); `smooth-shapes`: 4 passed; `smooth-shell`: 91 passed. **Tổng: 396 passed, 0 failed, 3 ignored** |
| `cargo build --release --locked -p smooth-shell --features msi` | **PASS** | Build thành công (`1m 36s`), `out\smooth.exe --version` -> `Smooth Pro 1.2.2` |
| `dotnet build installer\Smooth.wixproj ...` | **BLOCKED (Môi trường)** | Máy thiếu `.NET SDK` (`No .NET SDKs were found`), cần `.NET SDK` + `WiX Toolset 5.0.2` để đóng gói `.msi` cục bộ |
