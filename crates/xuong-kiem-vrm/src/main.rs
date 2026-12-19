//! Bin `kiem-vrm <tep> [--json]`: chỉ gọi thư viện.

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    std::process::exit(xuong_kiem_vrm::chay::chay(&args));
}
