//! Test đơn vị `go_cai` trên dữ liệu giả: hai dải tam giác (môi trên võng xuống, môi dưới phẳng) cài nhau.

use super::*;
use xuong_mat_hinh::be_mat::gan_nhat_tam;

const NX: usize = 21;
const NZ: usize = 9;
const BUOC: f32 = 5e-4;

/// Hai dải lưới NX × NZ (x ∈ [−5, 5] mm, z ∈ [0, 4] mm): môi trên y = 0,1 mm − `cai`·max(0, 1 − (x/2,5 mm)²) (pháp
/// tuyến xuống), môi dưới y = 0 (pháp tuyến lên). Trả (đỉnh, tam giác, nhãn, gương).
fn hai_dai(cai: f32) -> (Vec<Vec3>, Vec<[u32; 3]>, Vec<u8>, Vec<Option<u32>>) {
    let (mut d, mut t, mut nh, mut g) = (Vec::new(), Vec::new(), Vec::new(), Vec::new());
    for (s, nhan) in [(0usize, TREN), (1, DUOI)] {
        let goc = (s * NX * NZ) as u32;
        for iz in 0..NZ {
            for ix in 0..NX {
                let x = (ix as f32 - (NX / 2) as f32) * BUOC;
                let y = if nhan == TREN { 1e-4 - cai * (1.0 - (x / 2.5e-3).powi(2)).max(0.0) } else { 0.0 };
                d.push(Vec3::new(x, y, iz as f32 * BUOC));
                nh.push(nhan);
                g.push(Some(goc + (iz * NX + NX - 1 - ix) as u32));
            }
        }
        let id = |ix: usize, iz: usize| goc + (iz * NX + ix) as u32;
        for iz in 0..NZ - 1 {
            for ix in 0..NX - 1 {
                let (a, b, c, e) = (id(ix, iz), id(ix + 1, iz), id(ix, iz + 1), id(ix + 1, iz + 1));
                if nhan == TREN {
                    t.extend([[a, b, c], [b, e, c]]);
                } else {
                    t.extend([[a, c, b], [b, c, e]]);
                }
            }
        }
    }
    (d, t, nh, g)
}

/// Khoảng cách nhỏ nhất từ đỉnh dải trên tới mặt dải dưới (dáng `p`).
fn khe_min(p: &[Vec3], t: &[[u32; 3]]) -> f32 {
    let duoi: Vec<&[u32; 3]> = t.iter().filter(|x| x[0] as usize >= NX * NZ).collect();
    (0..NX * NZ).map(|i| duoi.iter().map(|x| p[i].distance(gan_nhat_tam(p[i], p[x[0] as usize], p[x[1] as usize], p[x[2] as usize]).0)).fold(f32::INFINITY, f32::min)).fold(f32::INFINITY, f32::min)
}

#[test]
fn go_hai_dai_cai_nhau() {
    let (d, t, nh, g) = hai_dai(4e-4);
    let vao = VaoGoCai { dinh: &d, tam: &t, nhan: &nh, len: Vec3::Y, guong: &g, chan: &[] };
    let ts = ThamSoGoCai::default();
    let r = go_cai(&vao, &ts).expect("gỡ được");
    let p: Vec<Vec3> = d.iter().zip(&r.delta).map(|(a, b)| *a + *b).collect();
    let khe = khe_min(&p, &t);
    println!("cặp {} → {}, sâu {:.3} mm, dời max {:.3} mm, p95 {:.3}, {} vòng, khe {:.3} mm, lật {}, lệch gương {:.1e}", r.so_cap_truoc, r.so_cap_sau, r.sau_truoc * 1e3, r.dich_max * 1e3, r.dich_p95 * 1e3, r.so_vong, khe * 1e3, r.lat, r.lech_guong);
    assert!(r.so_cap_truoc > 0 && r.so_cap_sau == 0);
    assert!(khe >= 0.9 * ts.khe, "khe sau gỡ {khe}");
    assert!(r.dich_max < 5e-4 && r.lat == 0 && r.lech_guong < 1e-7);
    // Môi trên chỉ lên, môi dưới chỉ xuống.
    assert!((0..d.len()).all(|i| if nh[i] == TREN { r.delta[i].y >= -1e-9 } else { r.delta[i].y <= 1e-9 }));
}

#[test]
fn khong_cai_thi_khong_doi() {
    let (mut d, t, nh, g) = hai_dai(0.0);
    d.iter_mut().take(NX * NZ).for_each(|p| p.y = 5e-4);
    let vao = VaoGoCai { dinh: &d, tam: &t, nhan: &nh, len: Vec3::Y, guong: &g, chan: &[] };
    let r = go_cai(&vao, &ThamSoGoCai::default()).expect("chạy");
    assert_eq!((r.so_cap_truoc, r.so_vong, r.so_dinh_dich), (0, 0, 0));
    assert!(r.delta.iter().all(|v| *v == Vec3::ZERO));
}

#[test]
fn loi_dau_vao_va_gioi_han_dich() {
    let (d, t, nh, g) = hai_dai(4e-4);
    let vao = VaoGoCai { dinh: &d, tam: &t, nhan: &nh[1..], len: Vec3::Y, guong: &g, chan: &[] };
    assert!(go_cai(&vao, &ThamSoGoCai::default()).is_err());
    let vao = VaoGoCai { nhan: &nh, ..vao };
    let ts = ThamSoGoCai { dich_toi_da: 1e-5, ..Default::default() };
    assert!(go_cai(&vao, &ts).is_err(), "dời quá giới hạn phải báo lỗi");
}
