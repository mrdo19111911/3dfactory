//! NGỪNG DÙNG 2026-12-11: lưới nghỉ được gỡ cặp môi cài sẵn lúc nạp (`go_cai`), không còn cặp cắt sẵn nên tầng
//! vành cài thừa; đã bỏ khỏi `lib.rs` (không biên dịch), giữ tệp làm hồ sơ.
//!
//! Hình sửa vành cài theo jawOpen (MAT-5.7 × MAT-5.6), dựng từ `moi_cai`. Hàm một mình ở khe nhỏ làm hai môi
//! đang cài trượt lên nhau; sửa bằng hai trường, kích MƯỢT theo jawOpen j (và Close c), không ngưỡng bật/tắt:
//! - GIỮ: trong vành (β = 1) bù đúng chuyển động hàm (−β·H(j), H tuyến tính hoá theo cát tuyến ở mốc giữ) nên hai
//!   môi ở đó KHÔNG dời tương đối khi đang ép; hệ số giữ h(j) = 1 tới `giu`, giảm thẳng về 0 ở `tha`; nhân (1 − c)
//!   vì Close tự bù phần tương đối của hàm (không bù hai lần).
//! - ÉP DẸT: ép affine lớp vành về mặt phẳng cụm (cặp cũ giữ nguyên, sâu × (1 − A)); A(j) = `EP_MAX`·[r(j/giu)
//!   − φ(j)], φ tăng thẳng 0 → 1 trên [`mo0`, `mo1`]: ép đủ trước khi thả giữ, mờ hết khi khe hàm đã lớn hơn độ cài.
//! - Với Close c: khi hàm đã mở (φ) thì ép MỀM (`moi_cai::ep_mem`, tính ở dáng đã khép khe sẵn có K), kích
//!   r(c/`C_EP`)·φ: Close sát 1 đưa hai môi về gần nhau mà vành vẫn ép, nên khe tách (1 − c)·khe hàm nhỏ cũng không
//!   trượt qua cài sâu. Ép phẳng ở dáng có K đang khép thì ép luôn khe K sẽ khép (khép hai lần → xuyên), nên phần
//!   khép K của Close chỉ bắt đầu sau `mo1` (`khep_cai`), khi ép phẳng đã chuyển hết sang ép mềm.
//! Mốc theo j_cai = độ cài / tốc độ tách của hàm ở vành (đo trên vùng hàm thật): luật chung, theo từng nhân vật.
//! Activation = tích các r(w/m) = min(w/m, 1) của `tron::kich_hoat` nên mỗi số hạng một hình sửa (13 hình).

use crate::kieu::{LoiMat, NutArkit, VaoVung, Vec3};
use crate::moi_cai::{vanh_cai, VanhCai};
use crate::moi_dong_moc::{truong_ham_muc, MOC_KHEP};
use crate::moi_guong::doi_xung_truong;
use crate::moi_kieu::HinhMoi;
use NutArkit::{JawOpen as J, MouthClose as C};

/// Hệ số ép tối đa: độ cài còn lại = (1 − `EP_MAX`) × độ cài (0,08 mm ở cài 0,52 mm).
pub const EP_MAX: f32 = 0.85;
/// Mốc theo j_cai: ép đủ và hết giữ phẳng, thả giữ xong, mờ ép từ–tới.
const K_GIU: f32 = 0.5;
const K_THA: f32 = 1.5;
const K_MO: [f32; 2] = [1.5, 1.85];
/// Phần khép K của Close tăng từ `mo1` tới max(`MOC_KHEP`, mo1 + `K_KHEP`·j_cai).
const K_KHEP: f32 = 0.2;
/// Close mà từ đó (ở hàm đã mở) vành được ép mềm đủ: khép từ đây tới 1 thì khe tách (1 − c)·khe hàm còn ≥ độ cài.
const C_EP: f32 = 0.5;
/// Bước jawOpen để đo tốc độ tách.
const BUOC: f32 = 1e-3;

/// Mốc jawOpen của hình sửa vành cài.
#[derive(Clone, Copy, Debug, Default)]
pub struct MocCai {
    pub j_cai: f32,
    pub giu: f32,
    pub tha: f32,
    pub mo: [f32; 2],
}

/// Một hình sửa: (tên, kích, delta).
pub type SuaCai = (String, Vec<(NutArkit, f32)>, Vec<Vec3>);

/// Kết quả dựng vành cài: hình sửa, mốc, trọng số vùng ép mềm ở dáng khép (Press × Close bớt phần ép của Press ở
/// đó theo trọng số này: vành đã ép dẹt, Press ép thêm thì ép hai lần).
#[derive(Clone, Debug, Default)]
pub struct VanhSua {
    pub sua: Vec<SuaCai>,
    pub moc: MocCai,
    pub trong_mem: Vec<f32>,
}

/// Đường kích phần khép K của Close khi có vành cài: các số hạng (mốc, hệ số) của Σ hệ số·min(j / mốc, 1) = đường
/// thẳng 0 tới `mo1`, lên 1 ở max(`MOC_KHEP`, mo1 + `K_KHEP`·j_cai), giữ 1 sau đó.
pub fn khep_cai(m: &MocCai) -> Vec<(f32, f32)> {
    let k0 = m.mo[1];
    let k1 = MOC_KHEP.max(k0 + K_KHEP * m.j_cai);
    vec![(k1, k1 / (k1 - k0)), (k0, -k0 / (k1 - k0))]
}

/// Phân vị `q` ∈ [0, 1] (sắp xếp tại chỗ); rỗng → None.
fn phan_vi(v: &mut [f32], q: f32) -> Option<f32> {
    v.sort_by(f32::total_cmp);
    v.get(((v.len().max(1) - 1) as f32 * q).round() as usize).copied()
}

/// Tốc độ tách (m / đơn vị jawOpen) theo pháp tuyến cụm ở các đỉnh cặp cắt: phân vị 25 % môi dưới − 75 % môi trên.
fn toc_tach(h: &HinhMoi, v: &VanhCai, dinh: &[Vec3], j0: &[Vec3]) -> Option<f32> {
    let (mut duoi, mut tren) = (Vec::new(), Vec::new());
    for &i in &v.dinh_cap {
        let p = dinh[i as usize];
        let c = v.cum.iter().min_by(|a, b| a.tam.distance(p).total_cmp(&b.tam.distance(p)))?;
        let x = -j0[i as usize].dot(c.n);
        if h.tren[i as usize] { tren.push(x) } else { duoi.push(x) }
    }
    let r = phan_vi(&mut duoi, 0.25)? - phan_vi(&mut tren, 0.75).unwrap_or(0.0);
    (r > 0.0).then_some(r)
}

/// Hình sửa vành cài + mốc. Không có cặp cắt sẵn → rỗng. Lỗi khi không dựng được vùng hàm hoặc hàm không tách môi.
pub fn sua_cai(h: &HinhMoi, vao: &VaoVung, dinh: &[Vec3], tam: &[[u32; 3]]) -> Result<VanhSua, LoiMat> {
    let Some(v) = vanh_cai(h, dinh, tam) else { return Ok(VanhSua::default()) };
    let ham = |j: f32| truong_ham_muc(vao, dinh, &[j]).and_then(|mut x| x.pop()).ok_or_else(|| LoiMat::ThieuDuLieu("vùng hàm thật (jawOpen)".into()));
    let j0: Vec<Vec3> = ham(BUOC)?.into_iter().map(|d| d / BUOC).collect();
    let rho = toc_tach(h, &v, dinh, &j0).ok_or_else(|| LoiMat::Khac("jawOpen không tách hai môi ở vành cài".into()))?;
    let j_cai = v.sau / rho;
    let m = MocCai { j_cai, giu: K_GIU * j_cai, tha: K_THA * j_cai, mo: K_MO.map(|k| k * j_cai) };
    // Giữ: −β·H(giu)/giu (cát tuyến: sai lệch với H(j) ~ j·(giu − j)·H'' — dưới 1 µm).
    let giu: Vec<Vec3> = ham(m.giu)?.iter().zip(&v.beta).map(|(d, &b)| -*d * (b / m.giu)).collect();
    // Ép mềm tính ở dáng đã khép khe sẵn có (K của Close): điểm hai môi sẽ khép vào nhau dời như nhau.
    let mut k = h.khep.clone();
    doi_xung_truong(&mut k, &h.guong);
    let y: Vec<Vec3> = dinh.iter().zip(&k).map(|(a, b)| *a + *b).collect();
    let ep: Vec<Vec3> = v.ep.iter().map(|d| *d * EP_MAX).collect();
    // Ép mềm tuyến tính theo phần K đã khép: mem(nghỉ) + c·k(j)·[mem(nghỉ + K) − mem(nghỉ)] (k = đường kích của K).
    let mem: Vec<Vec3> = v.ep_mem(h, dinh).iter().map(|d| *d * EP_MAX).collect();
    let dmem: Vec<Vec3> = v.ep_mem(h, &y).iter().zip(&mem).map(|(a, b)| *a * EP_MAX - *b).collect();
    let nhan = |d: &[Vec3], k: f32| -> Vec<Vec3> { d.iter().map(|x| *x * k).collect() };
    let (g, t) = (m.giu, m.tha);
    let (a, b) = (m.mo[0], m.mo[1]);
    let mut ra: Vec<SuaCai> = Vec::with_capacity(13);
    // Giữ h(j)·j = j − j·[t·r(j/t) − g·r(j/g)] / (t − g), × (1 − c).
    for (ten, kich, k) in [("j", vec![(J, 1.0)], 1.0), ("tha", vec![(J, 1.0), (J, t)], -t / (t - g)), ("giu", vec![(J, 1.0), (J, g)], g / (t - g))] {
        ra.push((format!("moi.cai.giu.{ten}"), kich.clone(), nhan(&giu, k)));
        let mut kc = kich;
        kc.push((C, 1.0));
        ra.push((format!("moi.cai.giu.{ten}_mouthClose"), kc, nhan(&giu, -k)));
    }
    // Ép phẳng r(j/g) − φ, φ = [b·r(j/b) − a·r(j/a)] / (b − a); ép mềm φ·r(c/C_EP).
    ra.push(("moi.cai.ep".into(), vec![(J, g)], ep.clone()));
    for (ten, m_, k) in [("mo1", b, b / (b - a)), ("mo0", a, -a / (b - a))] {
        ra.push((format!("moi.cai.ep.{ten}"), vec![(J, m_)], nhan(&ep, -k)));
        ra.push((format!("moi.cai.mem.{ten}_mouthClose"), vec![(J, m_), (C, C_EP)], nhan(&mem, k)));
    }
    for (mk, k) in khep_cai(&m) {
        ra.push((format!("moi.cai.mem.khep@{mk:.4}_mouthClose"), vec![(J, mk), (C, 1.0), (C, C_EP)], nhan(&dmem, k)));
    }
    Ok(VanhSua { sua: ra, moc: m, trong_mem: v.trong_mem(h, &y) })
}
