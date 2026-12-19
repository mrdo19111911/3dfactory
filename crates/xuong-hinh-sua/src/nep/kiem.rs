//! Test đơn vị của nguồn "nep" trên ống tay giả (`gia`): không gập → không uốn; gập sâu → có uốn, bán kính tới tâm
//! khớp của mọi đỉnh dời nằm trong [nghỉ − lõm LBS, max(nghỉ, LBS)] (không lồi, không lõm thêm), chỉ mặt trong dời.

use super::{khop_nep, nguon_nep, CauHinhNep};
use crate::gia::{lbs_gia, ma_tran_gap, xuong};
use crate::kieu::{NhanVat, Vec3};
use xuong_do_da::kieu::VungKhop;

/// Ống giả + một đỉnh lẻ (không tam giác, theo xương gốc) cao 1,75 m để cỡ người (chiều cao lưới) như người thật —
/// bán kính vùng của thước theo cỡ người.
fn nv_gia() -> NhanVat {
    let mut nv = crate::gia::nv_gia();
    nv.dinh.push(Vec3::new(0.0, nv.dinh[0].y - 1.75, 0.0));
    let da = nv.da.as_mut().unwrap();
    da.xuong.push(0);
    da.trong_so.push(1.0);
    da.con_tro.push(da.xuong.len() as u32);
    nv
}

#[test]
fn khong_gap_khong_uon() {
    let nv = nv_gia();
    let m = ma_tran_gap(&nv, 0.0, 0.0);
    let x = lbs_gia(&nv, &m);
    let vg = [VungKhop::moi(xuong(&nv, "cang_tay"))];
    assert!(nguon_nep(&nv, &vg, &m, &x, &CauHinhNep::default(), 1.0).is_none());
}

#[test]
fn gap_sau_giu_ban_kinh() {
    let nv = nv_gia();
    let b = xuong(&nv, "cang_tay");
    let m = ma_tran_gap(&nv, 140.0, 0.0);
    let x = lbs_gia(&nv, &m);
    let kh = khop_nep(&nv, b, &m).expect("khớp gập");
    assert!((kh.theta.to_degrees() - 140.0).abs() < 0.5, "θ {}", kh.theta.to_degrees());
    let kq = nguon_nep(&nv, &[VungKhop::moi(b)], &m, &x, &CauHinhNep::default(), 1.0).expect("ống gập 140° phải có ô chồng");
    let c1 = kh.m_cha.transform_point3(kh.c0);
    let lom = nv.dinh.iter().zip(&x).map(|(p, q)| p.distance(kh.c0) - q.distance(c1)).fold(0.0f32, f32::max);
    let mut doi = 0;
    for (v, (&p, &y)) in nv.dinh.iter().zip(&kq.y).enumerate() {
        if y == x[v] {
            continue;
        }
        doi += 1;
        let (r0, rx, ry) = (p.distance(kh.c0), x[v].distance(c1), y.distance(c1));
        assert!(ry <= r0.max(rx) + 1e-5 && ry >= (r0 - lom).min(rx) - 1e-5, "đỉnh {v}: r0 {r0} LBS {rx} uốn {ry}");
        let psi = kh.tru(p).2;
        assert!(psi > 0.0 && psi < std::f32::consts::PI, "đỉnh {v} mặt ngoài bị dời (ψ {psi})");
    }
    assert!(doi > 0 && kq.khop.len() == 1, "phải dời đỉnh");
}
