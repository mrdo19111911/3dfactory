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

/// Cây hộp bao của phần thân `v` ở dáng hiện tại `than` (dùng chung cho `day_ra` và `nang_che`).
pub fn kc_vung(than: &[Vec3], v: &Vung) -> KcLuoi {
    let con: Vec<Vec3> = v.dinh.iter().map(|&i| than[i as usize]).collect();
    KcLuoi::moi(&con, &v.tam)
}

/// Đẩy đỉnh `vt` ra nếu cách da (`kc` = `kc_vung`, dáng hiện tại) dưới `toi_thieu`, dọc pháp tuyến da. Chỉ đẩy ra, không kéo vào:
/// vải bắc qua nếp lõm (đáy ngực to) chứ không lún theo nếp. Hỏi song song theo khúc.
pub fn day_ra(kc: &KcLuoi, vt: &mut [Vec3], toi_thieu: f32) {
    let luong = std::thread::available_parallelism().map_or(1, |n| n.get());
    let co = vt.len().div_ceil(luong).max(1);
    std::thread::scope(|s| {
        for khuc in vt.chunks_mut(co) {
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

/// Số lượt tối đa của `nang_che`.
const LUOT_NANG: usize = 4;

/// Vải ôm da theo đỉnh, còn giữa các đỉnh mặt vải là phẳng: chỗ da cong lồi (gò mu, đáy ngực) hoặc khi thân đổi mạnh thì giữa
/// hai đỉnh vải da nhô ra ngoài mặt vải (chấm da lộ qua vải). Lấy thêm điểm mẫu trên mỗi mặt vải (tâm và ba trung điểm cạnh),
/// hỏi khoảng cách có dấu tới da (`kv` = `kc_vung`); điểm nào cách da dưới `kc` (hoặc lún trong da) thì nâng ba đỉnh của mặt
/// dọc pháp tuyến da đủ để điểm đó cách đúng `kc`: đỉnh k dời `thiếu·w_k/Σw²`, trung bình các ràng buộc chạm đỉnh (kiểu PBD).
/// Lặp tới khi hết điểm vi phạm; từ lượt hai chỉ xét mặt có đỉnh vừa dời.
pub fn nang_che(kv: &KcLuoi, tam: &[[u32; 3]], vt: &mut [Vec3], kc: f32) {
    const W: [Vec3; 4] = [Vec3::splat(1.0 / 3.0), Vec3::new(0.5, 0.5, 0.0), Vec3::new(0.0, 0.5, 0.5), Vec3::new(0.5, 0.0, 0.5)];
    let luong = std::thread::available_parallelism().map_or(1, |n| n.get());
    let co = tam.len().div_ceil(luong).max(1);
    let mut doi = vec![true; vt.len()];
    for _ in 0..LUOT_NANG {
        let ket: Vec<Vec<(u32, Vec3, Vec3)>> = std::thread::scope(|s| {
            let cac: Vec<_> = tam.chunks(co).enumerate().map(|(c, khuc)| {
                let (vt, doi) = (&*vt, &doi);
                s.spawn(move || {
                    let mut ra = Vec::new();
                    for (k, t) in khuc.iter().enumerate().filter(|(_, t)| t.iter().any(|&i| doi[i as usize])) {
                        let [a, b, d] = t.map(|i| vt[i as usize]);
                        for w in W {
                            let (sd, n) = kv.kc(a * w.x + b * w.y + d * w.z);
                            if sd < kc {
                                ra.push(((c * co + k) as u32, n * (kc - sd), w));
                            }
                        }
                    }
                    ra
                })
            }).collect();
            cac.into_iter().map(|h| h.join().unwrap()).collect()
        });
        if ket.iter().all(Vec::is_empty) {
            break;
        }
        let (mut dt, mut dem) = (vec![Vec3::ZERO; vt.len()], vec![0u32; vt.len()]);
        for (ti, thieu, w) in ket.into_iter().flatten() {
            let (t, s2) = (tam[ti as usize], w.length_squared());
            for (k, wk) in [w.x, w.y, w.z].into_iter().enumerate().filter(|e| e.1 > 0.0) {
                dt[t[k] as usize] += thieu * (wk / s2);
                dem[t[k] as usize] += 1;
            }
        }
        for (((p, d), c), m) in vt.iter_mut().zip(dt).zip(dem).zip(doi.iter_mut()) {
            *p += d / c.max(1) as f32;
            *m = c > 0;
        }
    }
}
