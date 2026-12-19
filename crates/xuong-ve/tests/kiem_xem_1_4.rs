//! Kiểm độc lập XEM-1.4: `Canh` nhiều vật vẽ đúng qua `BoVeGpu` (ảnh đích ngoài màn hình, KHÔNG mở cửa sổ).
//! Không lấy được card đồ hoạ → in "BỎ QUA: không có GPU" và qua.

use xuong_ve::canh_ve::BoVeGpu;
use xuong_ve::chup::AnhChup;
use xuong_ve::kieu::*;
use xuong_ve::thiet_bi::{DichVe, Gpu, KIEU_NGOAI_MAN};

const W: u32 = 160;
const H: u32 = 100;
const HOP: (Vec3, Vec3) = (Vec3::new(-1.0, -1.0, -0.1), Vec3::new(1.0, 1.0, 0.1));

struct Ve {
    gpu: Gpu,
    bv: BoVeGpu,
    dich: DichVe,
    anh: AnhChup,
    may: MayQuay,
}

fn mo() -> Option<Ve> {
    let gpu = match Gpu::ngoai_man() {
        Ok(g) => g,
        Err(e) => {
            println!("BỎ QUA: không có GPU ({e})");
            return None;
        }
    };
    let bv = BoVeGpu::moi(&gpu.may, &gpu.hang, KIEU_NGOAI_MAN);
    let dich = DichVe::moi(&gpu.may, W, H, KIEU_NGOAI_MAN);
    let anh = AnhChup::moi(&gpu.may, W, H, KIEU_NGOAI_MAN);
    let mut may = MayQuay::default();
    may.ti_le = W as f32 / H as f32;
    may.lenh(LenhCam::Truoc, HOP);
    Some(Ve { gpu, bv, dich, anh, may })
}

impl Ve {
    fn chup(&mut self, c: &Canh) -> Vec<u8> {
        self.bv.cap_nhat(c, &self.may);
        let mut lenh = self.gpu.may.create_command_encoder(&Default::default());
        self.bv.ve_vao(&mut lenh, &self.dich, &self.anh.nhin, [0, 0, W, H]);
        self.gpu.hang.submit([lenh.finish()]);
        self.bv.kho.het_khung();
        self.anh.doc_rgb(&self.gpu.may, &self.gpu.hang).unwrap()
    }
}

/// Tấm phẳng mặt +z: các hình chữ nhật (x0, x1, y0, y1), mỗi cái 4 đỉnh, 2 tam giác.
fn tam_phang(o: &[(f32, f32, f32, f32)]) -> LuoiVe {
    let mut l = LuoiVe::default();
    for &(x0, x1, y0, y1) in o {
        let b = l.vi_tri.len() as u32;
        l.vi_tri.extend([Vec3::new(x0, y0, 0.0), Vec3::new(x1, y0, 0.0), Vec3::new(x1, y1, 0.0), Vec3::new(x0, y1, 0.0)]);
        l.phap.extend([Vec3::Z; 4]);
        l.tam.extend([[b, b + 1, b + 2], [b, b + 2, b + 3]]);
    }
    l
}

fn vat(id: IdLuoi, m: [f32; 3], hien: bool) -> VatVe {
    VatVe { luoi: id, vat_lieu: VatLieu::Don(m), hien, ma_chon: 0 }
}

fn canh<'a>(v: &'a [VatVe], doan: &'a [Doan]) -> Canh<'a> {
    Canh { vat: v, den: &[], moi_truong: 0.0, nen: Nen::default(), san: false, doan, gizmo: None, khung_day: false, lenh_cam: None, hop: HOP, co_nguoi: 1.0 }
}

const DO: [f32; 3] = [1.0, 0.0, 0.0];
const LUC: [f32; 3] = [0.0, 1.0, 0.0];
fn la_do(p: &[u8]) -> bool {
    p[0] > 150 && p[1] < 60 && p[2] < 60
}
fn la_luc(p: &[u8]) -> bool {
    p[1] > 150 && p[0] < 60 && p[2] < 60
}
/// Đếm điểm thoả `f` ở nửa trái / nửa phải ảnh.
fn dem(rgb: &[u8], f: fn(&[u8]) -> bool) -> (usize, usize) {
    let mut ra = (0, 0);
    for (i, p) in rgb.chunks_exact(3).enumerate() {
        if f(p) {
            if (i as u32 % W) < W / 2 { ra.0 += 1 } else { ra.1 += 1 }
        }
    }
    ra
}

fn hai_tam(v: &mut Ve) -> (IdLuoi, IdLuoi) {
    let a = v.bv.kho.tai_luoi(&tam_phang(&[(-0.9, -0.1, -0.5, 0.5)]));
    let b = v.bv.kho.tai_luoi(&tam_phang(&[(0.1, 0.9, 0.05, 0.5), (0.1, 0.9, -0.5, -0.05)]));
    (a, b)
}

#[test]
fn a_b_c_an_hai_mau_bo() {
    let Some(mut v) = mo() else { return };
    let (a, b) = hai_tam(&mut v);
    // (b) hai vật hai màu ở đúng nửa
    let ca_hai = v.chup(&canh(&[vat(a, DO, true), vat(b, LUC, true)], &[]));
    let (do_t, do_p) = dem(&ca_hai, la_do);
    let (luc_t, luc_p) = dem(&ca_hai, la_luc);
    println!("đỏ trái/phải {do_t}/{do_p}, lục trái/phải {luc_t}/{luc_p}");
    assert!(do_t > 500 && do_p == 0, "đỏ phải ở nửa trái");
    assert!(luc_p > 500 && luc_t == 0, "lục phải ở nửa phải");
    // (a) vật ẩn == cảnh không có vật đó (từng byte)
    let an = v.chup(&canh(&[vat(a, DO, true), vat(b, LUC, false)], &[]));
    let chi_a = v.chup(&canh(&[vat(a, DO, true)], &[]));
    assert_eq!(an, chi_a, "vật hien=false vẫn ảnh hưởng ảnh");
    assert_eq!(dem(&an, la_luc), (0, 0));
    // ẩn vật ĐẦU: vật thứ hai vẫn đúng màu của nó (màu theo thể hiện không lệch)
    let an_dau = v.chup(&canh(&[vat(a, DO, false), vat(b, LUC, true)], &[]));
    assert_eq!(dem(&an_dau, la_do), (0, 0));
    assert!(dem(&an_dau, la_luc).1 > 500);
    // (c) bỏ lưới b rồi vẫn liệt kê nó trong cảnh: không panic, vật biến mất
    v.bv.kho.bo(b);
    v.bv.kho.bo(b);
    let sau_bo = v.chup(&canh(&[vat(a, DO, true), vat(b, LUC, true)], &[]));
    assert_eq!(sau_bo, chi_a, "bo(b) rồi vẽ: phải như cảnh chỉ có a");
    assert!(v.bv.kho.lay(b).is_none());
}

#[test]
fn d_ghi_dinh_doan_con() {
    let Some(mut v) = mo() else { return };
    let (a, b) = hai_tam(&mut v);
    let ds = [vat(a, DO, true), vat(b, LUC, true)];
    let truoc = v.chup(&canh(&ds, &[]));
    // dời tấm dưới của b (đỉnh 4..8) xuống 0,3 m
    let moi: Vec<Vec3> = [(0.1, -0.8), (0.9, -0.8), (0.9, -0.35), (0.1, -0.35)].iter().map(|&(x, y)| Vec3::new(x, y, 0.0)).collect();
    v.bv.kho.het_khung();
    v.bv.kho.ghi_dinh(b, 4, &moi, &[Vec3::Z; 4]);
    assert_eq!(v.bv.kho.byte_khung(), (4 * 24, 0), "byte ghi = len × 24");
    let sau = v.chup(&canh(&ds, &[]));
    assert_ne!(truoc, sau, "ghi_dinh phải đổi ảnh");
    // nửa trên ảnh (tấm trên của b + vật a phần trên) không đổi
    let tren = (H as usize / 2 - 6) * W as usize * 3;
    assert_eq!(truoc[..tren], sau[..tren], "phần không ghi phải giữ nguyên");
    // nửa trái (vật a) không đổi
    let trai = |r: &[u8]| r.chunks_exact(3).enumerate().filter(|(i, _)| (*i as u32 % W) < W / 2 - 2).flat_map(|(_, p)| p.to_vec()).collect::<Vec<u8>>();
    assert_eq!(trai(&truoc), trai(&sau));
    // lời gọi sai: không panic, không ghi byte
    v.bv.kho.het_khung();
    v.bv.kho.ghi_dinh(999, 0, &moi, &[Vec3::Z; 4]);
    v.bv.kho.ghi_dinh(b, 6, &moi, &[Vec3::Z; 4]);
    v.bv.kho.ghi_dinh(b, u32::MAX, &moi, &[Vec3::Z; 4]);
    v.bv.kho.ghi_dinh(b, 0, &moi[..2], &[Vec3::Z; 1]);
    assert_eq!(v.bv.kho.byte_khung(), (0, 0));
    assert_eq!(v.chup(&canh(&ds, &[])), sau, "lời gọi sai không được đổi ảnh");
}

#[test]
fn e_san_khung_day_doan() {
    let Some(mut v) = mo() else { return };
    v.may.nghieng = 0.35; // nhìn chếch xuống để thấy sàn
    let (a, b) = hai_tam(&mut v);
    let ds = [vat(a, DO, true), vat(b, LUC, true)];
    let mau_san = |p: &[u8]| [[194u8, 199, 204], [163, 168, 173]].iter().any(|m| m.iter().zip(p).all(|(x, y)| x.abs_diff(*y) <= 3));
    let mut c = canh(&ds, &[]);
    c.san = true;
    let co_san = v.chup(&c);
    c.san = false;
    let khong_san = v.chup(&c);
    let n_co = co_san.chunks_exact(3).filter(|p| mau_san(p)).count();
    let n_khong = khong_san.chunks_exact(3).filter(|p| mau_san(p)).count();
    println!("điểm màu sàn: có sàn {n_co}, không sàn {n_khong}");
    assert!(n_co > 50 && n_khong == 0);
    assert_ne!(co_san, khong_san);
    c.khung_day = true;
    let day = v.chup(&c);
    assert_ne!(day, khong_san, "khung_day phải đổi ảnh");
    // đoạn lam nằm SAU tấm đỏ (z = -0,05) vẫn phải hiện đè lên
    let doan = [(Vec3::new(-0.8, 0.0, -0.05), Vec3::new(-0.2, 0.0, -0.05), [0.0, 0.0, 1.0]), (Vec3::new(-0.5, -0.4, -0.05), Vec3::new(-0.5, 0.4, -0.05), [0.0, 0.0, 1.0])];
    let mut c2 = canh(&ds, &doan);
    c2.san = false;
    let co_doan = v.chup(&c2);
    let lam = |p: &[u8]| p[2] > 150 && p[0] < 150;
    let n_lam = dem(&co_doan, lam);
    println!("điểm lam (đoạn) trái/phải {n_lam:?}");
    assert!(n_lam.0 > 15 && n_lam.1 == 0, "đoạn phải đè lên vật");
    assert_eq!(dem(&khong_san, lam), (0, 0));
    // đoạn bị che hoàn toàn bởi tấm đỏ nhìn từ trước: điểm giữa đoạn (tâm tấm đỏ) có màu lam
    v.may.nghieng = 0.0;
    v.may.lenh(LenhCam::Truoc, HOP);
    let thang = v.chup(&canh(&ds, &doan));
    let giua = (0..W * H).map(|i| &thang[i as usize * 3..i as usize * 3 + 3]).filter(|p| lam(p)).count();
    println!("nhìn thẳng: {giua} điểm lam");
    assert!(giua > 15, "nhìn thẳng: đoạn sau tấm vẫn hiện ({giua} điểm)");
}

#[test]
fn f_tai_bo_200_khung() {
    let Some(mut v) = mo() else { return };
    let mut cu: Vec<IdLuoi> = Vec::new();
    let mut id = 0;
    for k in 0..200 {
        if id != 0 {
            v.bv.kho.bo(id);
            cu.push(id);
        }
        let dx = (k % 10) as f32 * 0.05;
        id = v.bv.kho.tai_luoi(&tam_phang(&[(-0.9 + dx, -0.1 + dx, -0.5, 0.5), (0.1, 0.9, -0.5, 0.5)]));
        let ds = [vat(id, DO, true)];
        let mut c = canh(&ds, &[]);
        c.khung_day = k % 3 == 0;
        let _ = v.chup(&c);
    }
    assert!(cu.iter().all(|i| v.bv.kho.lay(*i).is_none()), "lưới đã bỏ còn trong kho");
    assert!(v.bv.kho.lay(id).is_some());
    assert_eq!(cu.len(), 199);
    // lưới rỗng + lưới chỉ số hỏng: không panic
    let rong = v.bv.kho.tai_luoi(&LuoiVe::default());
    let mut hong = tam_phang(&[(-0.5, 0.5, -0.5, 0.5)]);
    hong.tam.push([0, 1, 77]);
    hong.phap.pop();
    let h = v.bv.kho.tai_luoi(&hong);
    let ds = [vat(rong, DO, true), vat(h, LUC, true)];
    let mut c = canh(&ds, &[]);
    c.khung_day = true;
    let _ = v.chup(&c);
}
