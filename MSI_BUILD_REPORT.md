# MSI_BUILD_REPORT.md

- **Phiên bản mục tiêu:** `1.2.0` (`Smooth-Pro-1.2.0-x64.msi`)
- **Script sử dụng:** `build-msi.ps1`, `installer/Smooth.wixproj`, `installer/Smooth.wxs`
- **Biên dịch binary MSI (`cargo build --release --locked -p smooth-shell --features msi`):** **PASS** (`Smooth Pro 1.2.0`)
- **Trạng thái đóng gói WiX MSI:** **CHƯA THỂ TẠO TRÊN MÁY LOCAL** do máy thiếu `.NET SDK` (`No .NET SDKs were found`) để chạy `dotnet build installer\Smooth.wixproj`. Không tạo file `.msi` giả.
- **Output hiện có trong `out/`:**
  - `out\smooth.exe` (bản build `--features msi`, `Smooth Pro 1.2.0`)
  - `out\SHA256SUMS.txt`
  - `out\BUILD_INFO.txt`
- **Hướng khắc phục để tạo `.msi`:** Cài đặt .NET SDK (ví dụ .NET 8/10 SDK) trên Windows hoặc push tag `v1.2.0` lên GitHub Actions (`.github/workflows/release.yml` tự động cài `dotnet-version: '10.0.x'` và chạy `.\build-msi.ps1`).
