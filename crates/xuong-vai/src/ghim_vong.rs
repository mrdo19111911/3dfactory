//! CHỈ GHIM MỘT VÒNG (VAI-3.6 vòng 5, hướng A). Ghim mọi đỉnh sát da (|kc| ≤ ngưỡng) làm vải dính vào mông/đáy
//! chậu: khi ngồi xổm da thân giãn, cạnh 1,5 mm nối hai ghim cứng thành 29 mm (giãn 1863 %), không ràng buộc dài
//! nào thắng được hai ghim cứng. Váy thật chỉ treo ở cạp/eo (áo ở vòng ngực/vai), phần còn lại tự do + va chạm.
//! Luật: với mỗi VỎ (thành phần liên thông qua cạnh mảnh + cạnh hàn) có ghim, nếu tập ghim của vỏ có vòng ôm trục
//! thân thì chỉ giữ VÒNG CAO NHẤT: ngưỡng cao t lớn nhất sao cho {ghim của vỏ có cao ≥ t} vẫn có vòng ôm trục
//! (tìm nhị phân trên các cao đã sắp; tập lồng nhau nên đơn điệu), rồi mở dải thêm `DAI_VONG` xuống dưới.
//! Vỏ có ghim không ôm trục (dây, mảnh lệch một bên) → giữ nguyên ghim. Cao = toạ độ dọc trục thân hướng lên (+y).
//! Tất định: sắp theo (cao, chỉ số).
//! CHƯA NỐI (đo 2026-12-12, cùng `proxy_gop` + `ghim_khung`): đứng tệ hơn ghim cả vùng sát da (LowerBody 5,4 → 10,1 %,
//! Skirt 3,5 → 10,4 % proxy: phần tự do võng theo trọng lực, 1 vòng Gauss–Seidel không giữ nổi), ngồi xổm vẫn
//! 300–600 % → giữ để thử lại, `ghim_lui` không gọi.

use crate::ghim_than::{co_vong_kin, truc_than};
use crate::kieu::Vec3;

/// Bề dày dải vòng ghim (m) mở thêm xuống dưới ngưỡng vòng kín cao nhất.
pub const DAI_VONG: f32 = 0.01;

/// Mã thành phần (gốc union-find nhỏ nhất) của mỗi đỉnh qua `canh`.
fn ma_vo(n: usize, canh: &[(u32, u32)]) -> Vec<u32> {
    let mut cha: Vec<u32> = (0..n as u32).collect();
    fn goc(c: &mut [u32], mut x: u32) -> u32 {
        while c[x as usize] != x {
            c[x as usize] = c[c[x as usize] as usize];
            x = c[x as usize];
        }
        x
    }
    for &(a, b) in canh {
        let (ra, rb) = (goc(&mut cha, a), goc(&mut cha, b));
        cha[ra.max(rb) as usize] = ra.min(rb);
    }
    (0..n as u32).map(|i| goc(&mut cha, i)).collect()
}

/// Thu `chon` về vòng cao nhất của mỗi vỏ (xem đầu tệp). `than` = đỉnh thân nghỉ, `le` = lề lát trục thân (m).
pub fn chi_vong_cao(dinh: &[Vec3], canh: &[(u32, u32)], chon: &[bool], than: &[Vec3], le: f32) -> Result<Vec<bool>, String> {
    let n = dinh.len();
    let ma = ma_vo(n, canh);
    let mut ra = chon.to_vec();
    let mut vo: Vec<u32> = (0..n).filter(|&i| chon[i]).map(|i| ma[i]).collect();
    vo.sort_unstable();
    vo.dedup();
    for &r in &vo {
        let cua: Vec<bool> = (0..n).map(|i| chon[i] && ma[i] == r).collect();
        let (o, mut h) = truc_than(than, dinh, &cua, le)?;
        if h.y < 0.0 {
            h = -h;
        }
        if !co_vong_kin(dinh, canh, &cua, (o, h)) {
            continue;
        }
        // Cao giảm dần; tiền tố k phần tử đầu = {cao ≥ cao[k−1]}.
        let mut ds: Vec<(f32, u32)> = (0..n as u32).filter(|&i| cua[i as usize]).map(|i| (dinh[i as usize].dot(h), i)).collect();
        ds.sort_by(|a, b| b.0.total_cmp(&a.0).then(a.1.cmp(&b.1)));
        let thu = |k: usize| {
            let mut c = vec![false; n];
            ds[..k].iter().for_each(|&(_, i)| c[i as usize] = true);
            co_vong_kin(dinh, canh, &c, (o, h))
        };
        let (mut lo, mut hi) = (1usize, ds.len());
        while lo < hi {
            let giua = (lo + hi) / 2;
            if thu(giua) { hi = giua } else { lo = giua + 1 }
        }
        let t = ds[hi - 1].0 - DAI_VONG;
        for &(c, i) in &ds {
            ra[i as usize] = c >= t;
        }
    }
    Ok(ra)
}
