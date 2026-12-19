//! xuong-xem [file.glb]: mở cửa sổ xem, tự nạp lại khi file đổi. Không có file thì hiện nhân vật giả.
//! Chỉ gọi `khoi_chay::chay`; mọi việc nằm trong thư viện.

fn main() {
    let doi_so: Vec<String> = std::env::args().skip(1).collect();
    let ma = xuong_xem::khoi_chay::chay(&doi_so);
    if ma != 0 {
        std::process::exit(ma);
    }
}
