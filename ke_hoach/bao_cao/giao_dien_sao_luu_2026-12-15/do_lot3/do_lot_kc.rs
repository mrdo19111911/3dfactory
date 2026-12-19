//! Đẩy đồ lót ra khỏi da thật sau khi đổi dáng: buộc theo tam giác gần nhất ở dáng gốc không đủ khi thân đổi mạnh (ngực to
//! 200 % chồm xuống vải ở nếp dưới ngực). Chỉ dựng cây hộp bao trên phần thân gần vải (cắt sẵn lúc buộc), hỏi từng đỉnh
//! (song song theo khúc), đỉnh nào sát hơn `toi_thieu` thì dời dọc pháp tuyến da tới đúng chừng đó.
use xuong_kieu::kieu::Vec3;
use xuong_va_cham::kc_luoi::KcLuoi;
use xuong_va_cham::kieu::TruongKc;

/// Phần thân gần vải: chỉ số đỉnh thân (theo thứ tự đỉnh cục bộ) và tam giác theo chỉ số cục bộ.
pub struct Vung {
    pub dinh: Vec<u32>,
    pub tam: Vec<[u32; 3]>,
}

/// Cắt phần thân (`tam` toàn thân) có tam giác ở trong 6 cm quanh một đỉnh vải `vai` (dáng gốc, `goc` = đỉnh thân gốc).
pub fn cat_vung(goc: &[Vec3], tam: &[[u32; 3]], vai: &[Vec3]) -> Vung {
    const O: f32 = 0.06;
    let o = |p: Vec3| [(p.x / O).floor() as i32, (p.y / O).floor() as i32, (p.z / O).floor() as i32];
    let co: std::collections::HashSet<[i32; 3]> = vai.iter().map(|p| o(*p)).collect();
    let gan = |t: &[u32; 3]| {
        let c = o((goc[t[0] as usize] + goc[t[1] as usize] + goc[t[2] as usize]) / 3.0);
        (-1..=1).any(|x| (-1..=1).any(|y| (-1..=1).any(|z| co.contains(&[c[0] + x, c[1] + y, c[2] + z]))))
    };
    let mut moi = vec![u32::MAX; goc.len()];
    let (mut dinh, mut ra) = (Vec::new(), Vec::new());
    for t in tam.iter().filter(|t| gan(t)) {
        ra.push(t.map(|i| {
            if moi[i as usize] == u32::MAX {
                moi[i as usize] = dinh.len() as u32;
                dinh.push(i);
            }
            moi[i as usize]
        }));
    }
    Vung { dinh, tam: ra }
}

/// Đỉnh trùng vị trí (glTF tách đỉnh ở cạnh cứng) cùng một nhóm: `rep[i]` = nhóm của đỉnh i; `xom[g]` = nhóm kề của g.
pub struct Xom {
    pub rep: Vec<u32>,
    pub xom: Vec<Vec<u32>>,
}

pub fn dung_xom(vt: &[Vec3], tam: &[[u32; 3]]) -> Xom {
    let mut nhom: std::collections::HashMap<[i32; 3], u32> = std::collections::HashMap::new();
    let rep: Vec<u32> = vt.iter().map(|p| {
        let k = [(p.x * 1e4).round() as i32, (p.y * 1e4).round() as i32, (p.z * 1e4).round() as i32];
        let n = nhom.len() as u32;
        *nhom.entry(k).or_insert(n)
    }).collect();
    let mut xom = vec![Vec::new(); nhom.len()];
    for t in tam {
        for k in 0..3 {
            let (a, b) = (rep[t[k] as usize], rep[t[(k + 1) % 3] as usize]);
            if a != b && !xom[a as usize].contains(&b) {
                xom[a as usize].push(b);
                xom[b as usize].push(a);
            }
        }
    }
    Xom { rep, xom }
}

/// Làm mượt độ dời `dl` (theo nhóm) quanh các nhóm kề: vải dệt không trượt được nhiều như da, nên chỗ da giãn khác nhau
/// (đáy ngực to) không kéo hai đỉnh kề ra xa nhau quá.
pub fn lam_muot(x: &Xom, dl: &mut [Vec3], lan: usize) {
    let mut moi = dl.to_vec();
    for _ in 0..lan {
        for (g, nb) in x.xom.iter().enumerate() {
            if !nb.is_empty() {
                let tb = nb.iter().map(|&h| dl[h as usize]).sum::<Vec3>() / nb.len() as f32;
                moi[g] = dl[g] * 0.5 + tb * 0.5;
            }
        }
        dl.copy_from_slice(&moi);
    }
}

/// Đẩy đỉnh `vt` ra nếu cách da (`than` dáng hiện tại) dưới `toi_thieu`, dọc pháp tuyến da. Chỉ đẩy ra, không kéo vào:
/// vải bắc qua nếp lõm (đáy ngực to) chứ không lún theo nếp. Hỏi song song theo khúc.
pub fn day_ra(than: &[Vec3], v: &Vung, vt: &mut [Vec3], toi_thieu: f32) {
    let con: Vec<Vec3> = v.dinh.iter().map(|&i| than[i as usize]).collect();
    let kc = KcLuoi::moi(&con, &v.tam);
    let luong = std::thread::available_parallelism().map_or(1, |n| n.get());
    let co = vt.len().div_ceil(luong).max(1);
    std::thread::scope(|s| {
        for khuc in vt.chunks_mut(co) {
            let kc = &kc;
            s.spawn(move || {
                for p in khuc {
                    let (sd, n) = kc.kc(*p);
                    if sd < toi_thieu {
                        *p += n * (toi_thieu - sd);
                    }
                }
            });
        }
    });
}
