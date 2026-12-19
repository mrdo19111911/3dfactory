//! Hàm dùng chung cho test nhóm B (ban_le, khop_cau, can): nạp golden `xuong/vang/da/phu_*.npz` thành `NhanVat`,
//! `ChuyenDong`, `GhiPhu` (đọc `ra.phu_json`); so khung/da/đỉnh/bảng K với đáp án Python ở `so.rs`.
#![allow(dead_code)]

use xuong_kieu::kieu::{BoKhung, ChuyenDong, Da, LopXuong, NhanVat, Quat, TenVrm, Vec3, Xuong};
use xuong_phu::kieu::{BangK, GhiPhu};
use xuong_vang::kieu::Vang;
use xuong_vang::nap::{nap_voi, thu_muc_goc};

mod so;
pub use so::*;

/// Nạp golden bắt buộc (thiếu file → panic).
pub fn nap(ca: &str) -> Vang {
    nap_voi(&thu_muc_goc(), "da", ca, true).expect("nạp golden").expect("có golden")
}

/// Hai bản đáp án của `ca`, theo thứ tự (tên file, là_bản_f32):
/// 1. CHÍNH `<ca>_f32` — Python chạy với đầu vào ép f32 (đỉnh, khung nghỉ, độ dài: đúng cái `NhanVat` lưu) → so ở
///    ngưỡng gốc của `xuong/ke_hoach/02_da.md`;
/// 2. PHỤ `<ca>` — đầu vào f64: Rust lệch thêm do làm tròn đầu vào f32 → da nới 5e-6 (kiem/bien_ban/DA-2.5.toml,
///    DA-2.7.toml: Rust trùng 0 so Python ép f32).
pub fn hai_ban(ca: &str) -> [(String, bool); 2] {
    [(format!("{ca}_f32"), true), (ca.to_string(), false)]
}

/// Lệch lớn nhất mọi ô (kể cả hàng φ = 180°, sau làm tròn 5 số lẻ) giữa bảng thô và golden.
pub fn so_bang_ca(tho: &[f64], g: &BangK) -> f64 {
    tho.iter().zip(&g.k).map(|(&x, &y)| ((x * 1e5).round_ties_even() / 1e5 - y).abs()).fold(0.0, f64::max)
}

/// Khung từ `<tt>.ten/cha/nghi/dai/lop/vrm_ten/vrm_xuong` ("vao.khung" | "ra.khung_phu").
pub fn khung(v: &Vang, tt: &str) -> BoKhung {
    let k = |s: &str| format!("{tt}.{s}");
    let (ten, cha, nghi) = (v.chuoi(&k("ten")).unwrap(), v.i64(&k("cha")).unwrap(), v.mat4(&k("nghi")).unwrap());
    let (dai, lop) = (v.f64(&k("dai")).unwrap(), v.chuoi(&k("lop")).unwrap());
    let xuong = (0..ten.len()).map(|i| Xuong { ten: ten[i].clone(), cha: (cha[i] >= 0).then_some(cha[i] as usize),
                                              nghi: nghi[i], dai: dai[i] as f32, lop: LopXuong::tu_ten(&lop[i]).unwrap() })
        .collect();
    let vrm = v.chuoi(&k("vrm_ten")).unwrap().iter().zip(v.i64(&k("vrm_xuong")).unwrap())
        .map(|(t, i)| (TenVrm::tu_ten(t).unwrap(), i as usize)).collect();
    BoKhung::moi(xuong, vrm).unwrap()
}

fn da(v: &Vang, tt: &str) -> Da {
    let u = |s: &str| v.i64(&format!("{tt}.{s}")).unwrap().iter().map(|&x| x as u32).collect();
    Da { con_tro: u("con_tro"), xuong: u("xuong"), trong_so: v.f32(&format!("{tt}.trong_so")).unwrap() }
}

/// Nhân vật gốc (`vao.*`, chưa có phụ) hoặc nhân vật có phụ của Python (`ra.khung_phu` + `ra.da_phu`).
pub fn nhan_vat(v: &Vang, phu: bool) -> NhanVat {
    let tam = v.i64("vao.tam").unwrap().chunks(3).map(|c| [c[0] as u32, c[1] as u32, c[2] as u32]).collect();
    let (k, d) = if phu { ("ra.khung_phu", "ra.da_phu") } else { ("vao.khung", "vao.da") };
    NhanVat { ten: "vang".into(), dinh: v.vec3("vao.dinh").unwrap(), tam, khung: khung(v, k), da: Some(da(v, d)),
              ..Default::default() }
}

pub fn tu_the(v: &Vang) -> Vec<String> {
    v.chuoi("vao.tu_the.ten").unwrap()
}

/// Chuyển động các tư thế `ds` (khung f = ds[f]); `dau` = "vao" (bộ xương gốc) | "ra" (có phụ).
pub fn chuyen_dong(v: &Vang, dau: &str, ds: &[String]) -> ChuyenDong {
    let (mut xoay, mut tinh_tien) = (Vec::<Quat>::new(), Vec::<Vec3>::new());
    for t in ds {
        xoay.extend(v.quat(&format!("{dau}.xoay.{t}")).unwrap());
        tinh_tien.extend(v.vec3(&format!("{dau}.tinh_tien.{t}")).unwrap());
    }
    let b = xoay.len() / ds.len();
    ChuyenDong { ten: dau.into(), fps: 30.0, so_khung: ds.len(), so_xuong: b, xoay, tinh_tien, ..Default::default() }
}

/// Số trong đoạn JSON sau `"khoa": ` (vô hướng) hoặc mọi số trong mảng (lồng) sau `"khoa": [`.
fn so_sau(s: &str, khoa: &str) -> Option<Vec<f64>> {
    let i = s.find(&format!("\"{khoa}\": "))? + khoa.len() + 4;
    let r = &s[i..];
    let het = if r.starts_with('[') {
        let mut sau = 0;
        r.char_indices().find(|&(_, c)| { sau += (c == '[') as i32 - (c == ']') as i32; sau == 0 }).unwrap().0
    } else {
        r.find([',', '}']).unwrap()
    };
    Some(r[..het].split(['[', ']', ',']).filter_map(|x| x.trim().parse().ok()).collect())
}

fn chuoi_sau(s: &str, khoa: &str) -> Option<String> {
    let i = s.find(&format!("\"{khoa}\": \""))? + khoa.len() + 5;
    Some(s[i..i + s[i..].find('"').unwrap()].to_string())
}

/// Các ghi sửa khớp (`meta["phu"]["sua"]`) của Python dạng `GhiPhu` (có `bang_k`, `hinh`).
pub fn ghi_sua(v: &Vang) -> Vec<GhiPhu> {
    let s = v.chuoi("ra.phu_json").unwrap().concat();
    let s = &s[s.find("\"sua\": [").expect("phu_json có sua")..];
    s.split("{\"tren\": ").skip(1).map(|m| {
        let ten = m[m.find("\"ten\": [").unwrap() + 8..].split(']').next().unwrap()
            .split(',').map(|x| x.trim().trim_matches('"').to_string()).collect();
        let bang = so_sau(m, "bang_k").map(|k| BangK::moi(7, 8, k).unwrap());
        let h = so_sau(m, "hinh").map(|h| [h[0], h[1], h[2]]);
        GhiPhu { loai: if chuoi_sau(m, "kieu").as_deref() == Some("cau") { "khop_cau" } else { "ban_le" }.into(),
                 tren: m[1..m[1..].find('"').unwrap() + 1].to_string(), duoi: chuoi_sau(m, "duoi"), ten,
                 he_so: so_sau(m, "phan").unwrap().iter().map(|&x| x as f32).collect(),
                 ban_kinh: so_sau(m, "ban_kinh").unwrap()[0] as f32, rong: so_sau(m, "rong").unwrap()[0] as f32,
                 hinh: h, bang_k: bang, ..Default::default() }
    }).collect()
}

/// Kết quả chạy chuỗi Rust trên `vao.*`: nhân vật sau bản lề (trước khớp cầu), nhân vật cuối (đã ghi `ghi_chu`),
/// mọi ghi (xoắn, bản lề, khớp cầu).
pub struct Chuoi {
    pub sau_ban_le: NhanVat,
    pub cuoi: NhanVat,
    pub ghi: Vec<GhiPhu>,
}

/// Như Python `them_sua_khop(them_xoan(nv))` mặc định: xoắn → bản lề → khớp cầu (luật mặc định của từng loại).
pub fn chay_chuoi(v: &Vang) -> Chuoi {
    use xuong_phu::{ban_le::BanLe, khop_cau::KhopCau, kieu::XuongPhu, xoan::Xoan};
    let mut nv = nhan_vat(v, false);
    let mut ghi = Vec::new();
    let mut sau_ban_le = None;
    for x in [Box::new(Xoan::default()) as Box<dyn XuongPhu>, Box::new(BanLe::default()), Box::new(KhopCau::default())] {
        let luat = x.luat_mac_dinh(&nv.khung);
        let (moi, g) = x.them(&nv, &luat).unwrap();
        nv = moi;
        ghi.extend(g);
        if x.loai() == "ban_le" {
            sau_ban_le = Some(nv.clone());
        }
    }
    GhiPhu::them_vao(&ghi, &mut nv).unwrap();
    Chuoi { sau_ban_le: sau_ban_le.unwrap(), cuoi: nv, ghi }
}

/// Lệch lớn nhất giữa xoay/tịnh tiến của các xương `chon` ở chuyển động `cd` (cho bộ xương có phụ) và `ra.*` golden.
pub fn so_kenh(cd: &ChuyenDong, v: &Vang, ds: &[String], chon: &[usize]) -> (f64, f64) {
    let g = chuyen_dong(v, "ra", ds);
    let (mut lq, mut lt) = (0.0f64, 0.0f64);
    for f in 0..ds.len() {
        for &j in chon {
            let (a, b) = (cd.xoay[cd.o(f, j)], g.xoay[g.o(f, j)]);
            let d = if a.dot(b) < 0.0 { a + b } else { a - b };
            lq = lq.max(d.length() as f64);
            lt = lt.max((cd.tinh_tien[cd.o(f, j)] - g.tinh_tien[g.o(f, j)]).length() as f64);
        }
    }
    (lq, lt)
}
