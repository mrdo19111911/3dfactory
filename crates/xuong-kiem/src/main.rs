//! Bin `xuong-kiem`: chỉ chuyển tham số cho `xuong_kiem::lenh::chay`.
fn main() {
    std::process::exit(xuong_kiem::lenh::chay(std::env::args().skip(1).collect()));
}
