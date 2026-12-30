# MSI_BUILD_REPORT.md

- **Phiên bản mục tiêu:** `1.2.2` (`Smooth-Pro-1.2.2-x64.msi`)
- **Script sử dụng:** `build-msi.ps1`, `installer/Smooth.wixproj`, `installer/Smooth.wxs`
- **Biên dịch binary MSI (`cargo build --release --locked -p smooth-shell --features msi`):** **PASS** (`Smooth Pro 1.2.2`)
- **Trạng thái đóng gói WiX MSI trên máy local:** **BLOCKED (Thiếu `.NET SDK`)** — `dotnet --list-sdks` trả về rỗng (`No .NET SDKs were found`), nên `dotnet build installer\Smooth.wixproj` chưa thể chạy trực tiếp trên máy này. Không tạo file `.msi` giả.
- **Trạng thái ký số:** Chưa ký số cục bộ (không có chứng thư ký số trên máy).
- **Output hiện có trong `out/`:**
  - `out\smooth.exe` (bản build `--features msi` mới nhất `Smooth Pro 1.2.2`)
  - `out\SHA256SUMS.txt`
  - `out\BUILD_INFO.txt`
- **Hướng khắc phục để tạo `.msi`:** Cài đặt `.NET SDK 10.0.x` trên Windows rồi chạy `.\build-msi.ps1`, hoặc commit/push và chạy GitHub Actions workflow `.github/workflows/release.yml` (workflow tự cài `.NET SDK 10.0.x` và chạy `.\build-msi.ps1`).
