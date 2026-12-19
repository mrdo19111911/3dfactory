//! Gói sửa TOC-1.4: hàn đỉnh theo vị trí, kiểm lưới kín, `KcLuoi::moi_kiem` với lưới "thật".

use xuong_va_cham::gia::*;
use xuong_va_cham::han_dinh::han_dinh;
use xuong_va_cham::kiem_luoi::kiem_kin;
use xuong_va_cham::kieu::*;

const R: f32 = 0.1;
const TAM: Vec3 = Vec3::new(0.2, 1.0, -0.1);

/// Cầu giả bị tách đỉnh theo "đường may UV": mỗi đỉnh vòng trên kinh tuyến j = 0 được nhân đôi, tam giác
/// phía j = n−1 (cột cuối, quấn về j = 0) dùng bản sao → hở theo chỉ số dù kín về hình học.
fn cau_tach_seam() -> (Vec<Vec3>, Vec<[u32; 3]>, usize) {
    let (mut dinh, mut tam) = luoi_cau_gia(R, TAM);
    let (vong, n) = (31usize, 64usize);
    let mut sao = vec![0u32; vong];
    for (i, s) in sao.iter_mut().enumerate() {
        *s = dinh.len() as u32;
        dinh.push(dinh[i * n]);
    }
    for (k, t) in tam.iter_mut().enumerate() {
        // Dải giữa: 2 tam giác mỗi (vòng i, cột j); cột j = n−1 quấn về j = 0. Nắp: 2 tam giác mỗi j.
        let j = if k < 2 * n * (vong - 1) { (k / 2) % n } else { (k - 2 * n * (vong - 1)) / 2 };
        if j == n - 1 {
            for v in t.iter_mut() {
                if (*v as usize) < vong * n && *v as usize % n == 0 {
                    *v = sao[*v as usize / n];
                }
            }
        }
    }
    (dinh, tam, vong)
}

#[test]
fn seam_sau_han_kin_dau_dung() {
    let (dinh, tam, vong) = cau_tach_seam();
    let bc = kiem_kin(&tam);
    assert_eq!(bc.so_canh_bien, 2 * (vong + 1), "{bc:?}");
    let (d2, t2, anh_xa) = han_dinh(&dinh, &tam, 1e-6);
    assert_eq!((d2.len(), t2.len()), (dinh.len() - vong, tam.len()));
    assert!(anh_xa.iter().all(|&m| (m as usize) < d2.len()));
    assert!(kiem_kin(&t2).kin());
    let kc = KcLuoi::moi_kiem(&dinh, &tam, 1e-6).expect("hàn xong phải kín");
    assert_eq!(kc, KcLuoi::moi(&d2, &t2));
    let mut rng = XorShift::moi(SEED ^ 0x5EA);
    let (mut xet, mut sai) = (0, 0);
    for _ in 0..10_000 {
        // Dồn nửa số điểm sát đường may (z ≈ tam.z, x > tam.x) để thử đúng chỗ đã hàn.
        let p = if rng.f32() < 0.5 {
            TAM + rng.vec3(Vec3::new(0.0, -0.12, -0.01), Vec3::new(0.12, 0.12, 0.01))
        } else {
            rng.vec3(TAM - 0.25, TAM + 0.25)
        };
        let gt = (p - TAM).length() - R;
        if gt.abs() > 1e-3 {
            xet += 1;
            sai += ((kc.kc(p).0 < 0.0) != (gt < 0.0)) as usize;
        }
    }
    println!("seam đã hàn: sai dấu {sai}/{xet}");
    assert_eq!(sai, 0);
}

#[test]
fn luoi_thung_bao_loi_so_canh_bien() {
    let (dinh, mut tam) = luoi_cau_gia(R, TAM);
    for k in [1000usize, 500, 100] {
        tam.remove(k);
    }
    match KcLuoi::moi_kiem(&dinh, &tam, 1e-6) {
        Err(LoiLuoi::Ho(bc)) => {
            assert_eq!(bc.so_canh_bien, 9, "{bc:?}");
            println!("lỗi: {}", LoiLuoi::Ho(bc));
        }
        k => panic!("phải báo hở, được {k:?}"),
    }
}

#[test]
fn da_tap_lech_huong_lat_nguoc() {
    let (dinh, tam) = luoi_cau_gia(R, TAM);
    let mut thua = tam.clone();
    thua.push(tam[7]);
    assert!(matches!(KcLuoi::moi_kiem(&dinh, &thua, 1e-6), Err(LoiLuoi::DaTap(b)) if b.so_canh_da_tap == 3));
    let mut lat = tam.clone();
    lat[7].swap(1, 2);
    assert!(matches!(KcLuoi::moi_kiem(&dinh, &lat, 1e-6), Err(LoiLuoi::HuongLech(b)) if b.so_canh_lech_huong == 3));
    let nguoc: Vec<[u32; 3]> = tam.iter().map(|t| [t[0], t[2], t[1]]).collect();
    assert!(matches!(KcLuoi::moi_kiem(&dinh, &nguoc, 1e-6), Err(LoiLuoi::LatNguoc { the_tich }) if the_tich < 0.0));
    // Suy biến bị đếm, rỗng thì hợp lệ.
    assert_eq!(kiem_kin(&[[0, 0, 1]]).so_tam_suy_bien, 1);
    assert!(KcLuoi::moi_kiem(&[], &[], 1e-6).is_ok());
}

#[test]
fn han_xac_dinh_va_dung_sai() {
    let dinh = vec![Vec3::ZERO, Vec3::new(5e-4, 0.0, 0.0), Vec3::new(2e-3, 0.0, 0.0), Vec3::ZERO, Vec3::X];
    let tam = vec![[0, 2, 4], [1, 2, 4], [3, 1, 4]];
    let (d, t, m) = han_dinh(&dinh, &tam, 1e-3);
    assert_eq!(m, vec![0, 0, 1, 0, 2]);
    assert_eq!((d.len(), t), (3, vec![[0, 1, 2], [0, 1, 2]]), "[3,1,4] suy biến bị bỏ");
    let (d0, _, m0) = han_dinh(&dinh, &tam, 0.0);
    assert_eq!((d0.len(), m0), (4, vec![0, 1, 2, 0, 3]));
    assert_eq!(han_dinh(&dinh, &tam, 1e-3), han_dinh(&dinh, &tam, 1e-3));
}
