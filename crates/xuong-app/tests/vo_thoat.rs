//! Vỏ app (GD-7.0): móc lúc thoát (`Drop` → log trễ còn dở + tự lưu lần cuối nếu bẩn) và kiểm bất biến lưới
//! của tầng ở MỘT chỗ (thợ nền): lưới hỏng bị bỏ + ghi nhật ký, `khung()` không panic.
//! Mọi tệp ghi vào thư mục tạm hệ thống (để lại, không xoá).
use std::path::PathBuf;
use std::time::Duration;
use xuong_app::kieu::*;
use xuong_app::ung_dung::{dung_app_tai, DoiSo, UngDungXuong};
use xuong_app::{gia, tep, tu_luu};
use xuong_bang::chay_thu::{ctx_moi, dau_vao};
use xuong_ve::gia::BoVeGia;
use xuong_ve::kieu::{UngDung, Vec3};

fn tam(ten: &str) -> PathBuf {
    let s = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_nanos());
    let p = std::env::temp_dir().join(format!("xuong_app_thoat_{ten}_{}_{s}", std::process::id()));
    std::fs::create_dir_all(&p).unwrap();
    p
}

fn khung(u: &mut UngDungXuong, ctx: &egui::Context, bv: &mut BoVeGia) {
    ctx.run_pass(dau_vao(1280.0, 800.0, Vec::new(), 0.0), |c| u.giao_dien(c)).drop_without_applying_deltas();
    let _ = u.khung(1.0 / 60.0, bv);
}

fn than(ten: &str, v: f32) -> Lenh {
    Lenh::DatThanh { tang: TangId::Than, ten: ten.into(), cu: None, moi: Some(v) }
}

fn dong_tre(log: &std::path::Path) -> usize {
    std::fs::read_to_string(log).unwrap_or_default().lines().filter(|d| d.starts_with("tre: ")).count()
}

#[test]
fn drop_ghi_log_tre_con_do_va_tu_luu_lan_cuoi_khi_ban() {
    let goc = tam("ban");
    let log = goc.join("xuong.log");
    {
        let mut u = dung_app_tai(&DoiSo { gia: true, ..Default::default() }, &goc);
        let (ctx, mut bv) = (ctx_moi(), BoVeGia::default());
        for i in 1..=3 {
            assert!(u.cho_tinh_xong(Duration::from_secs(5)));
            khung(&mut u, &ctx, &mut bv);
            u.xu_ly(&[than("Tuổi", 0.1 * i as f32)]);
        }
        assert!(u.cho_tinh_xong(Duration::from_secs(5)));
        khung(&mut u, &ctx, &mut bv);
        assert!(u.tre.tong_mau() > 0, "phải có mẫu trễ");
        assert!(u.tu_luu.as_ref().unwrap().ban(&u.du_an), "dự án đã đổi sau khung đầu → bẩn");
        assert_eq!(dong_tre(&log), 0, "chưa đủ 10 s: chưa có dòng trễ trước khi thoát");
        assert!(tu_luu::tep_tu_luu(&goc.join("tu_luu")).is_empty(), "chưa đủ 60 s: chưa tự lưu");
        // giữ bản dự án lúc thoát để so
        std::fs::write(goc.join("ky_vong.json"), tep::sang_json(&u.du_an).unwrap()).unwrap();
    } // ← drop
    assert_eq!(dong_tre(&log), 1, "thoát phải ghi nốt dòng trễ còn dở");
    let ds = tu_luu::tep_tu_luu(&goc.join("tu_luu"));
    assert_eq!(ds.len(), 1, "thoát khi bẩn → đúng 1 tệp tự lưu: {ds:?}");
    let ky_vong = tep::tu_json(&std::fs::read_to_string(goc.join("ky_vong.json")).unwrap()).unwrap();
    assert_eq!(tep::mo(&ds[0]).unwrap(), ky_vong, "tệp tự lưu lúc thoát == dự án lúc thoát");
}

#[test]
fn thoat_khi_sach_khong_ghi_gi_va_goi_lai_vo_hai() {
    let goc = tam("sach");
    let mut u = dung_app_tai(&DoiSo { gia: true, ..Default::default() }, &goc);
    let (ctx, mut bv) = (ctx_moi(), BoVeGia::default());
    assert!(u.cho_tinh_xong(Duration::from_secs(5)));
    khung(&mut u, &ctx, &mut bv); // bắt đầu tính giờ tự lưu, dự án chưa đổi
    let kq = u.thoat();
    assert_eq!(kq.tu_luu, None, "dự án không đổi → không tự lưu");
    let lan2 = u.thoat();
    assert_eq!((lan2.ghi_log_tre, lan2.tu_luu), (false, None), "gọi lại: không còn gì để ghi");
    drop(u);
    assert!(tu_luu::tep_tu_luu(&goc.join("tu_luu")).is_empty());
    assert!(dong_tre(&goc.join("xuong.log")) <= 1);
}

/// Tầng GanDa trả lần lượt: phap ngắn, NaN, chỉ số tam giác ngoài khoảng, uv sai độ dài, rồi lưới đúng.
struct TangHong {
    lan: usize,
}

impl MayTang for TangHong {
    fn tang(&self) -> TangId {
        TangId::GanDa
    }
    fn tinh(&mut self, _d: &DuAn, _v: &[&KetQuaTang]) -> Result<KetQuaTang, LoiApp> {
        self.lan += 1;
        let tot = gia::luoi_ong(8, 1.0 + self.lan as f32, 0.1);
        let mut l = tot.clone();
        match self.lan {
            1 => l.phap.clear(),
            2 => l.vi_tri[3] = Vec3::new(f32::NAN, 0.0, 0.0),
            3 => l.tam[0][1] = l.vi_tri.len() as u32,
            4 => l.uv = Some(vec![Default::default(); 2]),
            _ => {}
        }
        Ok(KetQuaTang { tang: Some(TangId::GanDa), luoi: vec![l, tot], ..Default::default() })
    }
}

#[test]
fn luoi_hong_bi_bo_ghi_nhat_ky_khong_panic() {
    let mut may: Vec<Box<dyn MayTang>> =
        gia::bo_tang_gia(0).into_iter().filter(|t| t.tang != TangId::GanDa).map(|t| Box::new(t) as Box<dyn MayTang>).collect();
    may.push(Box::new(TangHong { lan: 0 }));
    let mut u = UngDungXuong::moi_voi_may(may, None);
    let (ctx, mut bv) = (ctx_moi(), BoVeGia::default());
    for i in 0..5 {
        if i > 0 {
            u.xu_ly(&[than("Chiều cao", 0.1 * i as f32)]);
        }
        assert!(u.cho_tinh_xong(Duration::from_secs(5)));
        khung(&mut u, &ctx, &mut bv);
        khung(&mut u, &ctx, &mut bv);
        let kq = u.kho.get(&TangId::GanDa).expect("tầng GanDa có kết quả");
        let so_luoi = if i < 4 { 1 } else { 2 };
        assert_eq!(kq.luoi.len(), so_luoi, "lần {}: lưới hỏng phải bị bỏ, lưới tốt giữ", i + 1);
    }
    let loi: Vec<String> = u.nhat_ky.xem().loi.iter().map(|d| d.noi_dung.clone()).collect();
    assert_eq!(loi.len(), 4, "4 lưới hỏng = 4 dòng nhật ký: {loi:?}");
    for (dong, kv) in loi.iter().zip(["phap", "vi_tri[3]", "tam[0]", "uv"]) {
        assert!(dong.contains("GanDa") && dong.contains("lưới #0") && dong.contains(kv), "{dong}");
    }
    assert!(u.canh.vat.len() >= 2, "lưới tốt vẫn lên cảnh");
}
