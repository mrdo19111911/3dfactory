# Đóng gói bản phát hành Windows (XUAT-7.2). Chỉ chuyển nguyên đối số sang dong_goi.py cùng thư mục.
# Ví dụ:  .\phat_hanh\dong_goi.ps1 --thu-sach        (thử khô: ra thư mục mới, không zip)
#         .\phat_hanh\dong_goi.ps1 --thu-sach --zip  (ra zip khi đã đủ exe và hết "chờ miền")
$ErrorActionPreference = "Stop"
python "$PSScriptRoot\dong_goi.py" @args
exit $LASTEXITCODE
