# MSI_BUILD_REPORT.md

- **Phiên bản mục tiêu:** `1.2.0` (`Smooth-Pro-1.2.0-x64.msi`), commit `8dd417a`
- **Script sử dụng:** `build-msi.ps1`, `installer/Smooth.wixproj`, `installer/Smooth.wxs`
- **Biên dịch binary MSI (`cargo build --release --locked -p smooth-shell --features msi`):** **PASS**
- **SHA-256 `out\smooth.exe`:** `3EBA1033ACEEBA333FA3B963FA273515BDF1957CB9623693BE4B5BFA69D24BCB`
- **Trạng thái đóng gói WiX MSI trên máy local:** **BLOCKED (Thiếu `.NET SDK`)** — `dotnet --list-sdks` trả về rỗng (`No .NET SDKs were found`), nên `dotnet build installer\Smooth.wixproj` chưa thể chạy trực tiếp trên máy này. Không tạo file `.msi` giả.
- **Lưu ý file `out\Smooth-Pro-1.2.0-x64.msi` hiện có:** File hiện tại trong `out\` (`70244D955C23D25207A8436786C7080DC5AE1D6B410FB28090C29A8C11E21483`) được tạo lúc `15:53` trước commit `8dd417a`. Để có bản `.msi` mới nhất chứa `8dd417a`, có thể cài `.NET SDK 10.0.x` trên máy hoặc tải artifact từ GitHub Actions workflow `.github/workflows/release.yml` (tag `v1.2.0` đã được push).
- **Trạng thái ký số:** Chưa ký số cục bộ (không có chứng thư ký số trên máy).
- **Output hiện có trong `out/`:**
  - `out\smooth.exe` (bản build `--features msi` mới nhất từ `8dd417a`)
  - `out\SHA256SUMS.txt`
  - `out\BUILD_INFO.txt`
