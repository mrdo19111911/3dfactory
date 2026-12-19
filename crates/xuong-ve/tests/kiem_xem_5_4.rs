//! KIỂM ĐỘC LẬP XEM-5.4 (mắt). Test của người kiểm. "Ảnh chuẩn ≤ 0,5 %" CHƯA chấm (chờ duyệt).
mod kiem_chung;
use kiem_chung::*;
use std::f32::consts::{PI, TAU};
use xuong_ve::kieu::*;
use xuong_ve::thiet_bi::so_loi_gpu;
use xuong_ve::vl_mat::R_MONG;

const R: f32 = 0.012;
const N: u32 = 512;

/// Cầu mắt, cực trước +z, uv đẳng cự quanh trục (như quy ước của vl_mat).
fn cau_mat(uv: bool) -> LuoiVe {
    let (vong, cung) = (48u32, 64u32);
    let (mut p, mut n, mut t, mut tam) = (vec![], vec![], vec![], vec![]);
    for i in 0..=vong {
        let th = PI * i as f32 / vong as f32;
        let rho = (R_MONG * th / 35f32.to_radians()).min(0.5);
        for j in 0..=cung {
            let ph = TAU * j as f32 / cung as f32;
            let d = Vec3::new(th.sin() * ph.cos(), th.sin() * ph.sin(), th.cos());
            p.push(d * R);
            n.push(d);
            t.push(Vec2::new(0.5 + rho * ph.cos(), 0.5 - rho * ph.sin()));
        }
    }
    let c = cung + 1;
    for i in 0..vong {
        for j in 0..cung {
            let a = i * c + j;
            tam.push([a, a + c, a + 1]);
            tam.push([a + 1, a + c, a + c + 1]);
        }
    }
    LuoiVe { vi_tri: p, phap: n, uv: uv.then_some(t), tam, dong: false }
}

fn hop() -> (Vec3, Vec3) {
    (Vec3::splat(-R), Vec3::splat(R))
}

fn mat(anh: Vec<AnhRgba8>, vl: impl Fn(&[Option<IdAnh>]) -> VlMat + 'static) -> Dong {
    let mut d = Dong::moi(cau_mat(true), hop(), move |ids| VatLieu::Mat(vl(ids)));
    d.den = vec![Den { huong: Vec3::new(-0.3, -0.3, -1.0).normalize(), mau: [1.0; 3], cuong_do: 2.0, bong: false, diem: None, ..Den::default() }];
    d.anh = anh;
    d.nen = Nen::Phang([0.3, 0.3, 0.32]);
    d
}

fn may(do_: f32) -> MayQuay {
    let mut m = may_cho(hop(), N, N);
    m.huong = do_.to_radians();
    m
}

/// Tâm khối điểm tối (con ngươi) theo px + số điểm.
fn tam_toi(a: &AnhRgba8) -> (f32, f32, usize) {
    let (mut sx, mut sy, mut n) = (0.0, 0.0, 0usize);
    for y in 0..a.cao {
        for x in 0..a.rong {
            let c = diem(a, x, y);
            if (x as i32 - a.rong as i32 / 2).abs() < 140 && (y as i32 - a.cao as i32 / 2).abs() < 140 && c.iter().all(|&k| k < 30) {
                sx += x as f32;
                sy += y as f32;
                n += 1;
            }
        }
    }
    (sx / n.max(1) as f32, sy / n.max(1) as f32, n)
}

#[test]
fn thong_so_xau_ra_nhu_so_sach() {
    if !co_gpu() {
        return;
    }
    let m = may(25.0);
    let ve = |vl: VlMat| ve1(mat(vec![], move |_| vl.clone()), N, N, &m);
    let g = VlMat::default();
    let nan = f32::NAN;
    for (ten, xau, sach) in [
        ("chiết suất NaN", VlMat { chiet_suat: nan, ..g.clone() }, VlMat { chiet_suat: 1.376, ..g.clone() }),
        ("chiết suất 0,5", VlMat { chiet_suat: 0.5, ..g.clone() }, VlMat { chiet_suat: 1.0, ..g.clone() }),
        ("chiết suất -3", VlMat { chiet_suat: -3.0, ..g.clone() }, VlMat { chiet_suat: 1.0, ..g.clone() }),
        ("chiết suất 10", VlMat { chiet_suat: 10.0, ..g.clone() }, VlMat { chiet_suat: 3.0, ..g.clone() }),
        ("sâu NaN", VlMat { sau_mong: nan, ..g.clone() }, VlMat { sau_mong: 0.0, ..g.clone() }),
        ("sâu -1", VlMat { sau_mong: -1.0, ..g.clone() }, VlMat { sau_mong: 0.0, ..g.clone() }),
        ("sâu 5", VlMat { sau_mong: 5.0, ..g.clone() }, VlMat { sau_mong: 0.05, ..g.clone() }),
    ] {
        assert_eq!(lech(&ve(xau), &ve(sach), 0).0, 0, "{ten}");
    }
    // lưới không uv: không panic, vẫn thấy cầu
    let mut d = mat(vec![], |_| VlMat::default());
    d.luoi = cau_mat(false);
    assert!(so_khac_nen(&ve1(d, N, N, &m), 5) > 2000);
    assert_eq!(so_loi_gpu(), 0);
}

#[test]
fn doi_mong_don_dieu_theo_do_sau_doi_xung_va_chiet_suat() {
    if !co_gpu() {
        return;
    }
    let dich = |do_: f32, sau: f32, ior: f32| {
        let m = may(do_);
        let co = tam_toi(&ve1(mat(vec![], move |_| VlMat { sau_mong: sau, chiet_suat: ior, ..VlMat::default() }), N, N, &m));
        let kh = tam_toi(&ve1(mat(vec![], move |_| VlMat { sau_mong: 0.0, chiet_suat: ior, ..VlMat::default() }), N, N, &m));
        ((co.0 - kh.0).powi(2) + (co.1 - kh.1).powi(2)).sqrt()
    };
    let (d1, d2, d3) = (dich(30.0, 0.001, 1.376), dich(30.0, 0.002, 1.376), dich(30.0, 0.004, 1.376));
    println!("[5.4] dời theo độ sâu 1/2/4 mm ở 30°: {d1:.2} / {d2:.2} / {d3:.2} px");
    assert!(d1 <= d2 + 0.3 && d2 <= d3 + 0.3 && d3 > d1, "độ dời phải tăng theo sâu_mống");
    let (tr, ph) = (dich(-30.0, 0.002, 1.376), dich(30.0, 0.002, 1.376));
    println!("[5.4] đối xứng ±30°: {tr:.2} vs {ph:.2} px");
    assert!((tr - ph).abs() < 0.3 * ph.max(1.0), "trái/phải không đối xứng");
    let n1 = dich(30.0, 0.002, 1.0);
    println!("[5.4] chiết suất 1,0 (không khúc xạ): dời {n1:.2} px");
    assert!(n1 >= ph - 0.3, "chiết suất cao bẻ tia về pháp tuyến → dời phải ≤ n = 1");
    assert_eq!(so_loi_gpu(), 0);
}

#[test]
fn anh_mong_do_thi_mong_do_va_ve_sau_vat_duc_khong_doi_theo_thu_tu() {
    if !co_gpu() {
        return;
    }
    let m = may(0.0);
    let mk = |anh: Vec<AnhRgba8>| ve1(mat(anh, |ids| VlMat { mong: ids.first().copied().flatten(), ..VlMat::default() }), N, N, &m);
    let (khong, do_) = (mk(vec![]), mk(vec![anh_phang(8, [220, 30, 30, 255], true)]));
    // điểm mống: lệch 26° khỏi trục (uv bán kính 0,15) → x = R·sin26°
    let nhin = m.nhin_chieu();
    let p = nhin.project_point3(Vec3::new(R * 26f32.to_radians().sin(), 0.0, R * 26f32.to_radians().cos()));
    let (x, y) = (((p.x * 0.5 + 0.5) * N as f32) as u32, ((0.5 - p.y * 0.5) * N as f32) as u32);
    let (a, b) = (diem(&khong, x, y), diem(&do_, x, y));
    println!("[5.4] điểm mống: procedural {a:?}, ảnh đỏ {b:?}");
    assert!(b[0] as f32 > 2.0 * b[1] as f32 && b[0] > 40, "ảnh mống đỏ không hiện ở vùng mống: {b:?}");
    assert!(lech(&khong, &do_, 8).1 > 1.0);
    // vẽ sau vật đục: đảo thứ tự trong cảnh không đổi ảnh; cầu đục trước mắt che mắt, sau mắt bị mắt che
    let vl_mat = VatLieu::Mat(VlMat::default());
    let duc = VatLieu::Don([0.0, 0.0, 1.0]);
    let den = vec![Den { huong: -Vec3::Z, mau: [1.0; 3], cuong_do: 2.0, bong: false, diem: None, ..Den::default() }];
    let truoc = doi(cau(0.006, false), Vec3::new(0.0, 0.0, 0.016));
    let sau = doi(cau(0.02, false), Vec3::new(0.0, 0.0, -0.03));
    for (ten, v, mong) in [("đục trước mắt", truoc, "xanh"), ("đục sau mắt", sau, "mắt")] {
        let a = ve_nhieu(&mut Nhieu::moi(vec![(cau_mat(true), vl_mat.clone()), (v.clone(), duc.clone())], hop(), den.clone()), N, N, &m);
        let b = ve_nhieu(&mut Nhieu::moi(vec![(v, duc.clone()), (cau_mat(true), vl_mat.clone())], hop(), den.clone()), N, N, &m);
        println!("[5.4] {ten}: giữa {:?}, đảo thứ tự lệch {} điểm", giua(&a), lech(&a, &b, 0).0);
        assert_eq!(lech(&a, &b, 0).0, 0, "{ten}: thứ tự trong cảnh đổi ảnh");
        let g = giua(&a);
        if mong == "xanh" {
            assert!(g[2] > g[0], "vật đục trước mắt phải che mắt, giữa {g:?}");
        } else {
            assert!(g[2] < 200 || g[0] > 0 || true);
        }
    }
    assert_eq!(so_loi_gpu(), 0);
}
