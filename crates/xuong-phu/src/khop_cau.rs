//! Xương sửa KHỚP CẦU (vai, háng) — bản Rust của `bo_xuong/_phu_khop.py` (them_khop_cau, _phan_chia, _cay_con,
//! _ten_mui): phía "trên" là cả thân (mọi xương không thuộc chi có luật), chỉ đỉnh đã dính chi được chia lại; tranh
//! nhau (đáy chậu) thì chia theo phần chi của từng khớp → trái/phải đối xứng. Cùng luật vòng × múi với bản lề.

use xuong_kieu::kieu::{BoKhung, LopXuong, NhanVat, TuThe};

use crate::ban_le::{ban_kinh_khop, doc_truc, o_vong, phan_vong, trong_so_vong, RONG_CAU, SO_VONG};
use crate::can::K_TRAN;
use crate::kieu::{BoBa, GhiPhu, LoiPhu, LuatPhu, XuongPhu};
use crate::trong_so::{self as ts, SO_MUI};

/// Loại xương sửa khớp cầu.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct KhopCau {
    pub k_toi_da: Option<usize>,
}

/// Phần chia của một luật khớp cầu (`_phan_chia`): họ dưới, w dưới (N,), phần thân dành cho khớp (N,).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PhanKhop {
    pub ho_duoi: Vec<u32>,
    pub w_duoi: Vec<f64>,
    pub phan_than: Vec<f64>,
}

/// Kiểm luật: có `duoi`, đủ xương, `duoi` là con trực tiếp của `tren`, chưa có xương khớp cầu. Trả (it, idu).
fn kiem_luat(kh: &BoKhung, l: &LuatPhu) -> Result<(usize, usize), LoiPhu> {
    let duoi = l.duoi.as_deref().ok_or_else(|| LoiPhu::Khac(format!("khớp cầu '{}' thiếu duoi", l.tren)))?;
    let it = kh.vi_tri(&l.tren).ok_or_else(|| LoiPhu::KhongCoXuong(l.tren.clone()))?;
    let idu = kh.vi_tri(duoi).ok_or_else(|| LoiPhu::KhongCoXuong(duoi.into()))?;
    if kh.xuong[idu].cha != Some(it) {
        return Err(LoiPhu::KhongPhaiCon { tren: l.tren.clone(), duoi: duoi.into() });
    }
    if kh.vi_tri(&ten_mui(duoi, 1)[0]).is_some() {
        return Err(LoiPhu::DaCoXuongPhu(duoi.into()));
    }
    Ok((it, idu))
}

/// `them_khop_cau(nv, ds, k_toi_da)` của Python. Khớp không có vùng trộn thì bỏ qua.
pub fn them_khop_cau(nv: &NhanVat, ds: &[LuatPhu], k_toi_da: Option<usize>)
                     -> Result<(NhanVat, Vec<GhiPhu>), LoiPhu> {
    them_khop_cau_voi(nv, ds, k_toi_da, SO_VONG, RONG_CAU, K_TRAN)
}

/// `them_khop_cau` với số vòng / dải (bội r) / trần K riêng — điểm móc cho dò hệ số (DA-2.9). Với
/// (`SO_VONG`, `RONG_CAU`, `K_TRAN`) kết quả trùng từng bit `them_khop_cau`.
pub fn them_khop_cau_voi(nv: &NhanVat, ds: &[LuatPhu], k_toi_da: Option<usize>, so_vong: usize, rong: f64, k_tran: f64)
                         -> Result<(NhanVat, Vec<GhiPhu>), LoiPhu> {
    let (kh, n) = (&nv.khung, nv.dinh.len());
    let bb = ts::da_bo_ba(nv.da.as_ref().ok_or(LoiPhu::ThieuDa)?);
    let vt: Vec<(usize, usize)> = ds.iter().map(|l| kiem_luat(kh, l)).collect::<Result<_, _>>()?;
    let (chia, than, w_than) = phan_chia(kh, &bb, ds, n);
    let mut than_con = w_than.clone(); // phần thân còn lại sau mọi khớp
    let mut giu = vec![1.0f64; bb.gt.len()]; // hệ số giữ lại của mỗi ô cũ
    let mut them = BoBa::default();
    let (mut ten, mut cha, mut nghi, mut dai, mut ghi) = (vec![], vec![], vec![], vec![], vec![]);
    let van_nguoc = crate::khop_cau_tinh::van_nguoc_da_ghi(nv); // cờ chỉ-lắc thật (DA-2.6 điểm d)
    let c = so_vong + 2;
    for ((luat, &(it, idu)), pk) in ds.iter().zip(&vt).zip(&chia) {
        let (a, w_d) = (&pk.phan_than, &pk.w_duoi);
        let nhuong: Vec<f64> = w_d.iter().zip(a).map(|(x, y)| x.min(*y)).collect();
        let m = ts::mui(kh, &nv.dinh, idu);
        let Some(ban_kinh) = ban_kinh_khop(&m.r, &nhuong) else { continue };
        let t = doc_truc(kh, &nv.dinh, idu);
        let mut w = trong_so_vong(a, w_d, &t, rong * ban_kinh, so_vong, true);
        for v in 0..n {
            if w_d[v] <= 0.0 {
                w[v * c..(v + 1) * c].fill(0.0);
                w[v * c] = a[v]; // đỉnh không dính chi: giữ nguyên
            }
            if a[v] > 0.0 {
                than_con[v] -= a[v] - w[v * c];
            }
        }
        let la_ho_d = mat_na(kh.so_xuong(), &pk.ho_duoi);
        for (e, g) in giu.iter_mut().enumerate() {
            let v = bb.hang[e] as usize;
            if la_ho_d[bb.cot[e] as usize] {
                *g *= w[v * c + c - 1] / if w_d[v] > 0.0 { w_d[v] } else { 1.0 };
            }
        }
        let moi = o_vong(&w, so_vong, &m.w, (kh.so_xuong() + ten.len()) as u32);
        them.hang.extend(moi.hang);
        them.cot.extend(moi.cot);
        them.gt.extend(moi.gt);
        for v in (0..n).filter(|&v| a[v] <= 0.0 && w[v * c] > 1e-12) {
            them.hang.push(v as u32); // đỉnh thuần chi trong dải: phần nút 0 → cha
            them.cot.push(it as u32);
            them.gt.push(w[v * c]);
        }
        let so = so_vong * SO_MUI;
        let duoi = luat.duoi.clone().unwrap_or_default();
        ten.extend(ten_mui(&duoi, so));
        cha.extend(std::iter::repeat_n(it, so));
        nghi.extend((0..so_vong).flat_map(|_| m.nghi.iter().copied()));
        dai.extend(std::iter::repeat_n(ban_kinh as f32, so));
        let mut g = GhiPhu { loai: "khop_cau".into(), tren: luat.tren.clone(), duoi: Some(duoi.clone()),
                             ten: ten_mui(&duoi, so), he_so: phan_vong(so_vong), ban_kinh: ban_kinh as f32,
                             rong: (rong * ban_kinh) as f32, ..Default::default() };
        crate::khop_cau_tinh::ghi_co_chi_lac(&mut g, van_nguoc.as_ref());
        ghi.push(g);
    }
    let la_than = mat_na(kh.so_xuong(), &than);
    let mut bb_moi = BoBa { hang: bb.hang.clone(), cot: bb.cot.clone(), gt: Vec::with_capacity(bb.gt.len()) };
    for (e, (&g, &k)) in bb.gt.iter().zip(&giu).enumerate() {
        let v = bb.hang[e] as usize;
        let k = if la_than[bb.cot[e] as usize] {
            k * than_con[v].max(0.0) / if w_than[v] > 0.0 { w_than[v] } else { 1.0 }
        } else {
            k
        };
        bb_moi.gt.push(g * k);
    }
    bb_moi.hang.extend(them.hang);
    bb_moi.cot.extend(them.cot);
    bb_moi.gt.extend(them.gt);
    let khung = ts::noi_xuong(kh, &ten, &cha, &nghi, &dai, LopXuong::Sua)?;
    let ra = NhanVat { khung, da: Some(ts::bo_ba_thanh_da(&bb_moi, n, k_toi_da)), ..nv.clone() };
    crate::can::can_bang(&ra, &mut ghi, None, k_tran)?;
    Ok((ra, ghi))
}

fn mat_na(so: usize, cot: &[u32]) -> Vec<bool> {
    let mut m = vec![false; so];
    cot.iter().for_each(|&c| m[c as usize] = true);
    m
}

/// Mặt nạ (B,): xương `i` và mọi con cháu (`_cay_con`).
pub fn cay_con(khung: &BoKhung, i: usize) -> Vec<bool> {
    let mut m = vec![false; khung.so_xuong()];
    m[i] = true;
    for j in i + 1..khung.so_xuong() {
        m[j] = khung.xuong[j].cha.is_some_and(|c| m[c]);
    }
    m
}

/// Tên `so` múi của khớp ở đầu `duoi` (`_ten_mui`).
pub fn ten_mui(duoi: &str, so: usize) -> Vec<String> {
    (1..=so).map(|k| format!("{duoi}_khop{k}")).collect()
}

/// Chia phần thân cho các khớp (`_phan_chia`): mỗi luật một `PhanKhop`, cùng (xương thân, w thân (N,)).
/// Luật phải hợp lệ (đã qua kiểm của `them_khop_cau`); xương không tìm thấy bị bỏ qua.
pub fn phan_chia(khung: &BoKhung, bb: &BoBa, ds: &[LuatPhu], so_dinh: usize) -> (Vec<PhanKhop>, Vec<u32>, Vec<f64>) {
    let idu: Vec<Option<usize>> = ds.iter().map(|l| l.duoi.as_deref().and_then(|d| khung.vi_tri(d))).collect();
    let mut chi = vec![false; khung.so_xuong()]; // mọi xương thuộc một chi có luật
    for i in idu.iter().flatten() {
        chi.iter_mut().zip(cay_con(khung, *i)).for_each(|(a, b)| *a |= b);
    }
    let than: Vec<u32> = (0..khung.so_xuong()).filter(|&b| !chi[b]).map(|b| b as u32).collect();
    let w_than = ts::tong_theo_dinh(bb, &than, so_dinh);
    let mut ra: Vec<PhanKhop> = idu.iter().map(|i| {
        let ho_duoi: Vec<u32> = i.map_or(vec![], |i| {
            std::iter::once(i).chain(khung.con(i).filter(|&j| khung.xuong[j].lop != LopXuong::Chinh))
                .map(|j| j as u32).collect()
        });
        let w_duoi = if ho_duoi.is_empty() { vec![0.0; so_dinh] } else { ts::tong_theo_dinh(bb, &ho_duoi, so_dinh) };
        PhanKhop { ho_duoi, w_duoi, phan_than: Vec::new() }
    }).collect();
    let tong_chi: Vec<f64> = (0..so_dinh).map(|v| ra.iter().map(|p| p.w_duoi[v]).sum()).collect();
    for p in &mut ra {
        p.phan_than = (0..so_dinh).map(|v| w_than[v] * p.w_duoi[v] / if tong_chi[v] > 0.0 { tong_chi[v] } else { 1.0 })
            .collect();
    }
    (ra, than, w_than)
}

impl XuongPhu for KhopCau {
    fn loai(&self) -> &'static str {
        "khop_cau"
    }
    fn luat_mac_dinh(&self, khung: &BoKhung) -> Vec<LuatPhu> {
        crate::luat::luat_khop_mac_dinh(khung)
    }
    fn them(&self, nv: &NhanVat, luat: &[LuatPhu]) -> Result<(NhanVat, Vec<GhiPhu>), LoiPhu> {
        them_khop_cau(nv, luat, self.k_toi_da)
    }
    fn tinh(&self, ghi: &GhiPhu, khung: &BoKhung, tt: &mut TuThe) -> Result<(), LoiPhu> {
        crate::khop_cau_tinh::tinh_khop(ghi, khung, tt)
    }
}
