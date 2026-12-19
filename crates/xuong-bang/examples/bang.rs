//! `cargo run -p xuong-bang --example bang --offline -- <ten_bang>`: chạy MỘT bảng 2 khung KHÔNG cửa sổ với dữ liệu
//! giả, in tên bảng, số hình egui và các lệnh phát ra. Không tham số → liệt kê tên bảng. Tên sai → mã thoát 2.
//! (Chế độ mở cửa sổ thật sẽ thêm khi `xuong-ve` có `chay`.)
use std::process::ExitCode;
use xuong_bang::chay_thu::{chay_bang, ctx_moi, dau_vao};
use xuong_bang::kieu::Bang;
use xuong_bang::{bao_loi, bo_cuc, cay_xuong, chon_do, chon_toc, chuyen_dong, dong_thoi_gian, gia, goc_nhin};
use xuong_bang::{nut_gat, tao_mat, tao_than, thong_tin, thu_vien};

const TEN: [&str; 13] = [
    "thong_tin", "goc_nhin", "nut_gat", "cay_xuong", "tao_than", "tao_mat", "chon_toc", "chon_do", "chuyen_dong",
    "dong_thoi_gian", "thu_vien", "bao_loi", "bo_cuc",
];

/// Chạy bảng `b` 2 khung, in kết quả.
fn chay<B: Bang>(mut b: B, xem: B::Xem) {
    let ctx = ctx_moi();
    println!("bảng: {}", b.ten());
    for k in 0..2 {
        let kq = chay_bang(&ctx, &mut b, &xem, dau_vao(1280.0, 800.0, Vec::new(), k as f64 / 60.0));
        println!("khung {k}: {} hình, {} lệnh {:?}", kq.so_hinh, kq.lenh.len(), kq.lenh);
    }
}

/// Bố cục chung: 2 khung như mọi bảng, rồi in vùng 3D (điểm và % cửa sổ 1280×800) ở từng thẻ.
fn chay_bo_cuc() {
    chay(bo_cuc::BangBoCuc::default(), gia::bo_cuc());
    let (ctx, xem) = (ctx_moi(), gia::bo_cuc());
    for the in bo_cuc::The::TAT_CA {
        let mut b = bo_cuc::BangBoCuc { the, ..Default::default() };
        for k in 0..2 {
            chay_bang(&ctx, &mut b, &xem, dau_vao(1280.0, 800.0, Vec::new(), k as f64 / 60.0));
        }
        let v = b.vung_3d;
        println!("thẻ {}: vùng 3D {:?}, {:.1} % cửa sổ", the.chu(), v, v.area() / (1280.0 * 800.0) * 100.0);
    }
}

fn main() -> ExitCode {
    let Some(ten) = std::env::args().nth(1) else {
        println!("Các bảng: {}", TEN.join(", "));
        return ExitCode::SUCCESS;
    };
    match ten.as_str() {
        "thong_tin" => chay(thong_tin::BangThongTin::default(), gia::thong_tin()),
        "goc_nhin" => chay(goc_nhin::BangGocNhin::default(), gia::goc_nhin()),
        "nut_gat" => chay(nut_gat::BangNutGat::default(), gia::nut_gat()),
        "cay_xuong" => chay(cay_xuong::BangCayXuong::default(), gia::cay_xuong()),
        "tao_than" => chay(tao_than::BangTaoThan::default(), gia::tao_than()),
        "tao_mat" => chay(tao_mat::BangTaoMat::default(), gia::tao_mat()),
        "chon_toc" => chay(chon_toc::BangChonToc::default(), gia::chon_toc()),
        "chon_do" => chay(chon_do::BangChonDo::default(), gia::chon_do()),
        "chuyen_dong" => chay(chuyen_dong::BangChuyenDong::default(), gia::chuyen_dong()),
        "dong_thoi_gian" => chay(dong_thoi_gian::BangDongThoiGian::default(), gia::dong_thoi_gian()),
        "thu_vien" => chay(thu_vien::BangThuVien::default(), gia::thu_vien()),
        "bao_loi" => chay(bao_loi::BangBaoLoi::default(), gia::bao_loi()),
        "bo_cuc" => chay_bo_cuc(),
        _ => {
            eprintln!("Không có bảng '{ten}'. Các bảng: {}", TEN.join(", "));
            return ExitCode::from(2);
        }
    }
    ExitCode::SUCCESS
}
