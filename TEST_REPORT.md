# TEST_REPORT.md

**Thời điểm kiểm thử:** 2026-12-30  
**Phiên bản:** `Smooth Pro 1.2.0` (đã hợp nhất upstream + custom)  
**Toolchain:** `rustc 1.101.0 (4fe83d837 2026-12-22)`, `cargo 1.101.0 (6b5fa4792 2026-12-16)`

| Lệnh kiểm thử | Kết quả | Chi tiết |
|---|---|---|
| `cargo fmt --all -- --check` | **PASS** | Toàn bộ workspace đúng chuẩn `rustfmt` |
| `RUSTFLAGS="-Dwarnings" cargo clippy --workspace --all-targets --all-features --locked` | **PASS** | 0 lỗi, 0 cảnh báo |
| `cargo test --workspace --all-features --locked` | **PASS** | `smooth-compose`: 0; `smooth-core`: 232 unit + 6 integration (`garbage.rs`) = 238 passed; `smooth-motion`: 6 passed; `smooth-platform`: 51 passed (3 ignored); `smooth-shapes`: 4 passed; `smooth-shell`: 84 passed. **Tổng: 383 passed, 0 failed, 3 ignored** |
| `cargo build --release -p smooth-shell --locked` | **PASS** | Build thành công (`2m 07s`) |
| `cargo build --release --locked -p smooth-shell --features msi` (trong `build-msi.ps1`) | **PASS** | Build thành công (`1m 04s`), `smooth.exe --version` trả về `Smooth Pro 1.2.0` |
| `dotnet build installer\Smooth.wixproj ...` | **BLOCKED (Môi trường)** | Máy hiện không có .NET SDK (`No .NET SDKs were found`), cần .NET SDK + WiX Toolset để tạo file `.msi` |
