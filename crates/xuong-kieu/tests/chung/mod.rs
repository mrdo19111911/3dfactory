//! Phần dùng chung của các test vàng FK: nạp golden (in "BỎ QUA" khi thiếu) và dựng NhanVat/ChuyenDong
//! TỪ `vao.*` (không dùng `gia.rs`).

use xuong_kieu::chuyen_dong::ChuyenDong;
use xuong_kieu::da::Da;
use xuong_kieu::khung::{BoKhung, LopXuong, Xuong};
use xuong_kieu::luoi::{Hinh, NhanVat};
use xuong_kieu::ten_vrm::TenVrm;
use xuong_vang::kieu::Vang;
use xuong_vang::nap::nap;

/// Nạp `xuong/vang/loi/<ca>.npz`. Thiếu file → in "BỎ QUA" và trả None (test pass);
/// `XUONG_VANG_BAT_BUOC=1` → `nap` trả lỗi, `unwrap` làm test trượt.
pub fn nap_loi(ca: &str) -> Option<Vang> {
    let v = nap("loi", ca).unwrap();
    if v.is_none() {
        println!("BỎ QUA: thiếu golden loi/{ca}");
    }
    v
}

pub fn u32s(v: &Vang, k: &str) -> Vec<u32> {
    v.i64(k).unwrap().into_iter().map(|x| x as u32).collect()
}

/// NhanVat từ `vao.*` (khung, da CSR, nút gạt thưa, tam).
pub fn nhan_vat(v: &Vang) -> NhanVat {
    let (ten, cha) = (v.chuoi("vao.khung.ten").unwrap(), v.i64("vao.khung.cha").unwrap());
    let (nghi, dai) = (v.mat4("vao.khung.nghi").unwrap(), v.f64("vao.khung.dai").unwrap());
    let xuong = (0..ten.len())
        .map(|i| Xuong {
            ten: ten[i].clone(),
            cha: (cha[i] >= 0).then_some(cha[i] as usize),
            nghi: nghi[i],
            dai: dai[i] as f32,
            lop: LopXuong::Chinh,
        })
        .collect();
    let vrm = v.chuoi("vao.khung.vrm_ten").unwrap().iter().zip(v.i64("vao.khung.vrm_xuong").unwrap())
        .map(|(t, i)| (TenVrm::tu_ten(t).unwrap_or_else(|| panic!("tên VRM lạ {t}")), i as usize))
        .collect();
    let da = Da { con_tro: u32s(v, "vao.da.con_tro"), xuong: u32s(v, "vao.da.xuong"), trong_so: v.f32("vao.da.trong_so").unwrap() };
    let hinh = ten_hinh(v)
        .iter()
        .map(|t| Hinh {
            ten: t.clone(),
            chi_so: u32s(v, &format!("vao.hinh.{t}.chi_so")),
            delta: v.vec3(&format!("vao.hinh.{t}.delta")).unwrap(),
        })
        .collect();
    let tam = u32s(v, "vao.tam").chunks(3).map(|c| [c[0], c[1], c[2]]).collect();
    NhanVat {
        ten: "vang".into(),
        dinh: v.vec3("vao.dinh").unwrap(),
        tam,
        khung: BoKhung::moi(xuong, vrm).unwrap(),
        da: Some(da),
        hinh,
        ..Default::default()
    }
}

fn ten_hinh(v: &Vang) -> Vec<String> {
    v.khoa().iter().filter_map(|k| k.strip_prefix("vao.hinh.")?.strip_suffix(".chi_so").map(String::from)).collect()
}

/// ChuyenDong từ `vao.cd.*` (xoay hệ xương, tinh_tien hệ cha, kênh nút gạt theo tên).
pub fn chuyen_dong(v: &Vang, so_xuong: usize) -> ChuyenDong {
    let xoay = v.quat("vao.cd.xoay").unwrap();
    let hinh = ten_hinh(v).into_iter().map(|t| {
        let g = v.f32(&format!("vao.cd.hinh.{t}")).unwrap();
        (t, g)
    });
    ChuyenDong {
        ten: "vang".into(),
        fps: v.f64("vao.cd.fps").unwrap()[0] as f32,
        so_khung: xoay.len() / so_xuong,
        so_xuong,
        xoay,
        tinh_tien: v.vec3("vao.cd.tinh_tien").unwrap(),
        hinh: hinh.collect(),
        lap: true,
        meta: Default::default(),
    }
}
