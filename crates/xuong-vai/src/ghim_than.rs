//! Ghim mảnh rộng vào thân (VAI-3.1): chọn đỉnh ghim (vòng eo của váy, vòng vai của áo choàng: đỉnh có
//! |kc| ≤ `nguong` mét tới thân, giữ ≥ 1 vòng kín) + bám chúng vào thân (`bam_truot::bam_luoi`, Newton →
//! dựng lại đúng vị trí gốc); mỗi khung tính điểm đích theo thân mới (`bam_truot::ap_bam_pt`).
//!
//! Vòng kín = chu trình của đồ thị cạnh mảnh thu về các đỉnh đã chọn mà ÔM QUANH TRỤC THÂN (số vòng quấn ≠ 0:
//! tổng góc quét quanh trục dọc chu trình = ±2π), không chỉ là chu trình bất kỳ (tứ giác nhỏ trong một cung
//! có góc quét 0). Trục thân (`truc_than`): hướng = trục quán tính lớn nhất của đỉnh thân, đi qua trọng tâm
//! các đỉnh thân trong lát chứa các đỉnh đã chọn. Kiểm bằng union-find có thế góc (O(E α)). Không có → thêm
//! vòng biên của mảnh có trung bình |kc| nhỏ nhất (eo váy luôn là một vòng biên); vẫn không ôm thân → lỗi.
//! Đồ thị cạnh gồm cả cạnh "hàn" nối các đỉnh trùng vị trí (`ghim_lui::canh_han`): lưới GLB tách đỉnh theo
//! đường may thì vòng eo vẫn kín. Bản không panic cho mảnh thật (ngưỡng thích nghi, dải gần thân): `ghim_lui`.

use crate::bam_truot::{bam_luoi_dem, kiem_luoi};
use crate::ghim_lui::canh_han;
use crate::ke_tam::vong_bien;
use crate::kieu::{AnhXaBam, Ghim, GhimThan, Manh, ThanMac, TruongKc, Vec3};
use xuong_kieu::kieu::DVec3;
use xuong_kieu::lbs::phap_tuyen;

/// Chọn đỉnh ghim (tăng dần) và ánh xạ bám của chúng. Đầu vào hỏng → panic kèm lý do (xem `thu_chon_ghim`).
pub fn chon_ghim(m: &Manh, than: &ThanMac, than_kc: &dyn TruongKc, nguong: f32) -> GhimThan {
    thu_chon_ghim(m, than, than_kc, nguong).unwrap_or_else(|e| panic!("chon_ghim: {e}"))
}

/// Như `chon_ghim`, trả lỗi: đỉnh/kc không hữu hạn, chỉ số sai, thân suy biến, mảnh không có vòng kín nào.
pub fn thu_chon_ghim(m: &Manh, than: &ThanMac, than_kc: &dyn TruongKc, nguong: f32) -> Result<GhimThan, String> {
    let (kc, canh) = chuan_bi(m, than_kc)?;
    let chon = chon_vong(m, than, &kc, &canh, nguong)?
        .ok_or_else(|| format!("mảnh {}: không có vòng ghim nào ôm quanh trục thân (ngưỡng {nguong} m)", m.ten))?;
    bam_chon(m, than, &chon)
}

/// Kiểm lưới, |kc| mỗi đỉnh (lỗi nếu không hữu hạn) và cạnh đồ thị (kể cả cạnh hàn đỉnh trùng).
pub(crate) fn chuan_bi(m: &Manh, than_kc: &dyn TruongKc) -> Result<(Vec<f32>, Vec<(u32, u32)>), String> {
    kiem_luoi("mảnh", &m.dinh, &m.tam)?;
    let mut kc = Vec::with_capacity(m.dinh.len());
    for (i, &p) in m.dinh.iter().enumerate() {
        let d = than_kc.kc(p).0;
        if !d.is_finite() {
            return Err(format!("kc tới thân của đỉnh {i} không hữu hạn ({d})"));
        }
        kc.push(d.abs());
    }
    Ok((kc, canh_han(&m.dinh, &m.tam)))
}

/// Tập ghim theo ngưỡng (+ vòng biên gần thân nhất nếu cần) có ôm trục thân; không có → None.
pub(crate) fn chon_vong(m: &Manh, than: &ThanMac, kc: &[f32], canh: &[(u32, u32)], nguong: f32) -> Result<Option<Vec<bool>>, String> {
    let mut chon: Vec<bool> = kc.iter().map(|&d| d <= nguong).collect();
    let truc = truc_than(than.dinh, &m.dinh, &chon, nguong)?;
    if co_vong_kin(&m.dinh, canh, &chon, truc) {
        return Ok(Some(chon));
    }
    let vong = vong_bien(&m.tam);
    let tot = vong
        .iter()
        .filter(|v| v.len() >= 3)
        .map(|v| (v.iter().map(|&i| kc[i as usize] as f64).sum::<f64>() / v.len() as f64, v))
        .min_by(|a, b| a.0.total_cmp(&b.0));
    let Some(tot) = tot else { return Ok(None) };
    tot.1.iter().for_each(|&i| chon[i as usize] = true);
    Ok(co_vong_kin(&m.dinh, canh, &chon, truc).then_some(chon))
}

/// Bám các đỉnh `chon` vào thân.
pub(crate) fn bam_chon(m: &Manh, than: &ThanMac, chon: &[bool]) -> Result<GhimThan, String> {
    let dinh: Vec<u32> = (0..m.dinh.len() as u32).filter(|&i| chon[i as usize]).collect();
    let vt: Vec<Vec3> = dinh.iter().map(|&i| m.dinh[i as usize]).collect();
    let (bam, _) = bam_luoi_dem(&vt, than.dinh, than.tam)?;
    Ok(GhimThan { dinh, bam })
}

/// Trục thân (điểm, hướng đơn vị) quanh vùng ghim: hướng = véc-tơ riêng lớn nhất của hiệp phương sai đỉnh thân
/// (lặp luỹ thừa, f64); điểm = trọng tâm đỉnh thân nằm trong lát [min, max] (dọc hướng) của đỉnh `chon` ± `le`
/// (lát rỗng / không chọn gì → trọng tâm cả thân). Thân rỗng/suy biến → lỗi.
pub fn truc_than(than: &[Vec3], dinh: &[Vec3], chon: &[bool], le: f32) -> Result<(Vec3, Vec3), String> {
    if than.is_empty() {
        return Err("thân rỗng, không dựng được trục thân".into());
    }
    let tb = |it: &mut dyn Iterator<Item = &Vec3>| {
        let (s, n) = it.fold((DVec3::ZERO, 0usize), |(s, n), p| (s + p.as_dvec3(), n + 1));
        (n > 0).then(|| s / n as f64)
    };
    let g = tb(&mut than.iter()).unwrap();
    let mut c = [[0f64; 3]; 3];
    for p in than {
        let d = (p.as_dvec3() - g).to_array();
        (0..9).for_each(|k| c[k / 3][k % 3] += d[k / 3] * d[k % 3]);
    }
    let mut h = DVec3::new(0.3, 1.0, 0.2);
    for _ in 0..64 {
        let a = h.to_array();
        h = DVec3::from_array([0, 1, 2].map(|i| c[i][0] * a[0] + c[i][1] * a[1] + c[i][2] * a[2]));
        h = h.try_normalize().ok_or("thân suy biến (mọi đỉnh trùng nhau), không dựng được trục thân")?;
    }
    let hf = h.as_vec3();
    let doc = || dinh.iter().zip(chon).filter(|x| *x.1).map(|x| x.0.dot(hf));
    let (lo, hi) = doc().fold((f32::INFINITY, f32::NEG_INFINITY), |(a, b), t| (a.min(t), b.max(t)));
    let lat = tb(&mut than.iter().filter(|p| (lo - le..=hi + le).contains(&p.dot(hf))));
    Ok((lat.unwrap_or(g).as_vec3(), hf))
}

/// Đồ thị (đỉnh `dinh`, cạnh `canh`) thu về các đỉnh `chon` có chu trình ÔM QUANH trục (điểm, hướng) không:
/// union-find có thế góc (thế[x] = góc quét từ x tới gốc của nó); cạnh đóng chu trình có tổng góc quét
/// |w| > π (≈ 2π·số vòng quấn) → ôm trục. Góc mỗi cạnh = hiệu góc quanh trục quấn về (−π, π]. O(E α).
pub fn co_vong_kin(dinh: &[Vec3], canh: &[(u32, u32)], chon: &[bool], truc: (Vec3, Vec3)) -> bool {
    let (o, h) = truc;
    let u = h.any_orthonormal_vector();
    let v = h.cross(u);
    let goc: Vec<f64> = dinh.iter().map(|&p| ((p - o).dot(v) as f64).atan2((p - o).dot(u) as f64)).collect();
    let mut cha: Vec<u32> = (0..dinh.len() as u32).collect();
    let mut the = vec![0f64; dinh.len()];
    fn tim(cha: &mut [u32], the: &mut [f64], x: u32) -> (u32, f64) {
        let (mut r, mut s) = (x, 0.0);
        while cha[r as usize] != r {
            s += the[r as usize];
            r = cha[r as usize];
        }
        // Nén đường: mọi nút trên đường trỏ thẳng về gốc, thế cộng dồn.
        let (mut y, mut con) = (x, s);
        while cha[y as usize] != y {
            let tiep = cha[y as usize];
            let t = the[y as usize];
            (cha[y as usize], the[y as usize]) = (r, con);
            con -= t;
            y = tiep;
        }
        (r, s)
    }
    for &(a, b) in canh {
        if !(chon[a as usize] && chon[b as usize]) {
            continue;
        }
        let mut d = goc[b as usize] - goc[a as usize];
        d -= std::f64::consts::TAU * (d / std::f64::consts::TAU).round();
        let ((ra, sa), (rb, sb)) = (tim(&mut cha, &mut the, a), tim(&mut cha, &mut the, b));
        // sa = góc a → gốc; góc b → gốc = sb. Chu trình a → b → gốc ← a: w = d + sb − sa.
        if ra == rb {
            if (d + sb - sa).abs() > std::f64::consts::PI {
                return true;
            }
            continue;
        }
        // Gắn ra dưới rb: thế[ra] = góc ra → rb = −sa + d + sb.
        cha[ra as usize] = rb;
        the[ra as usize] = -sa + d + sb;
    }
    false
}

/// Điểm đích mỗi ghim trên thân đã biến dạng (`dinh_than_moi`, cùng topology `tam_than`), độ mềm `mem`.
/// Chỉ số ghim theo thứ tự `gt.dinh`. Cấp phát pháp tuyến thân + kết quả; muốn không cấp phát → `cap_nhat_ghim_vao`.
pub fn cap_nhat_ghim(gt: &GhimThan, dinh_than_moi: &[Vec3], tam_than: &[[u32; 3]], mem: f32) -> Vec<Ghim> {
    let mut pt = Vec::new();
    phap_tuyen(dinh_than_moi, tam_than, &mut pt);
    let mut ra = vec![Ghim { dinh: 0, dich: Vec3::ZERO, mem }; gt.dinh.len()];
    cap_nhat_ghim_vao(gt, dinh_than_moi, tam_than, &pt, mem, &mut ra);
    ra
}

/// Lõi không cấp phát: `pt` = pháp tuyến đỉnh thân mới, `ra.len() == gt.dinh.len()`. Trả số đích không hữu hạn
/// (thân hỏng → đích NaN, `xuong_pbd::ghim` bỏ qua ghim đó và đếm; không che).
pub fn cap_nhat_ghim_vao(gt: &GhimThan, dinh: &[Vec3], tam: &[[u32; 3]], pt: &[Vec3], mem: f32, ra: &mut [Ghim]) -> u32 {
    assert_eq!(ra.len(), gt.dinh.len(), "cap_nhat_ghim_vao: ra phải cùng số ghim");
    let mut hong = 0u32;
    for (i, g) in ra.iter_mut().enumerate() {
        let dich = mot_dich(&gt.bam, i, dinh, tam, pt);
        hong += (!dich.is_finite()) as u32;
        *g = Ghim { dinh: gt.dinh[i], dich, mem };
    }
    hong
}

/// Đích của ghim thứ i (cùng công thức `bam_truot::ap_bam_pt`).
fn mot_dich(ax: &AnhXaBam, i: usize, dinh: &[Vec3], tam: &[[u32; 3]], pt: &[Vec3]) -> Vec3 {
    let [a, b, c] = tam[ax.tam_than[i] as usize].map(|k| k as usize);
    let w = ax.bary[i];
    let x = w.x * dinh[a] + w.y * dinh[b] + w.z * dinh[c];
    x + ax.cao[i] * (w.x * pt[a] + w.y * pt[b] + w.z * pt[c]).normalize()
}
