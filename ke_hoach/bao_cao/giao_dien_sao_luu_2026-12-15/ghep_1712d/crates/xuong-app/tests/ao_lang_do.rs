//! Áo đung đưa khi nhân vật ĐỨNG YÊN (`#[ignore]`, Antonia thật + Bộ công sở): sau `dat_lai`, vạt rơi ra sao theo số bước —
//! vận tốc đỉnh, độ cao vạt, phần vạt nằm NGANG mà 5 cm ngay dưới không có thân (lơ lửng), độ lún vào thân. Đòi: lắng trong 2 s,
//! lắng xong phần ngang lơ lửng ≤ `NGANG` %, không lún sâu hơn lúc mới đặt lại, đặt lại lần nữa ở cùng tư thế không dời đỉnh nào.
//! `DO_GIAY` = các giây của clip `DO_CLIP` (mặc định ngồi), `DO_BO` = bộ đồ, `DO_DUMP` = thư mục ghi lưới.
use std::collections::BTreeMap;
use std::time::Duration;
use xuong_app::kieu::*;
use xuong_app::ung_dung::UngDungXuong;
use xuong_kieu::kieu::{lbs, Vec3};
use xuong_vai::ao_nhanh::{AoNhanh, BoRong};
use xuong_vai::kieu::{ThanMac, TruongKc};
use xuong_vai::lop_duoi::LopDuoi;
use xuong_vai::mac_khung::DT;

/// Phần trăm diện tích vạt được phép nằm ngang lơ lửng sau khi lắng (nếp gấp quanh nút buộc). ĐO 2026-12-17: trước khi sửa 30 % (ngồi 2,0 s).
const NGANG: f32 = 6.0;

fn ghi<T: Copy>(f: String, v: &[T]) {
    // SAFETY: T là Vec3/[u32; 3] (12 byte liền nhau, không đệm).
    std::fs::write(f, unsafe { std::slice::from_raw_parts(v.as_ptr().cast::<u8>(), std::mem::size_of_val(v)) }).unwrap();
}

#[test]
#[ignore = "cần Antonia + đồ thật"]
fn dung_yen_thi_roi_toi_khi_lang() {
    let goc = xuong_app::ghep::goc_du_an();
    let n = xuong_app::ghep::nguon_tu_tep(&xuong_nguon::doc_ncm::tep_mac_dinh(&goc)).expect("nạp Antonia");
    let mut u = UngDungXuong::moi_ghep(n, None);
    let env = |t: &str, m: &str| std::env::var(t).unwrap_or(m.into());
    let bo_ten = env("DO_BO", "bo_cong_so");
    u.xu_ly(&[Lenh::MacDo { id: bo_ten.clone(), mac: true }]);
    assert!(u.cho_tinh_xong(Duration::from_secs(900)), "{:?}", u.nhat_ky.xem());
    let (bo, than, nv) = u.kho[&TangId::Vai].du_lieu.ao_bo.clone().unwrap();
    let (stt, bo) = bo.iter().enumerate().find_map(|(i, b)| Some((i, b.clone()?))).unwrap();
    let tm = ThanMac { dinh: &than, tam: &nv.tam, khung: &nv.khung, da: nv.da.as_ref().unwrap(), moc: &[] };
    let (mut a, br) = (AoNhanh::moi(&bo, &tm), BoRong::moi(&bo, &tm));
    let duoi = LopDuoi::moi(&bo, br.manh.iter().map(|(i, r)| (*i, &r.xa_ghim[..])));
    a.bat_mo_phong(br);
    let clip = env("DO_CLIP", "ngoi");
    u.xu_ly(&[Lenh::ChonClip { cu: None, moi: Some(clip.clone()) }]);
    let dump = std::env::var("DO_DUMP").ok();
    for (lan, giay) in env("DO_GIAY", "2.0,0.5,1.0,1.5,3.0,4.0,2.5,2.0").split(',').enumerate() {
        u.xu_ly(&[Lenh::DatGiay(giay.parse().unwrap())]);
        assert!(u.cho_tinh_xong(Duration::from_secs(300)), "{:?}", u.nhat_ky.xem());
        let mut moi = BTreeMap::from([(TangId::Dong, u.kho[&TangId::Dong].clone())]);
        u.tao_dang_toc_vai(&mut moi);
        let mt = moi[&TangId::Dong].du_lieu.ma_tran_da.clone().unwrap();
        let l0 = moi[&TangId::Vai].luoi[stt].clone();
        let mut than_da = Vec::new();
        lbs(&nv, u.kho[&TangId::Dong].du_lieu.tu_the.as_ref().unwrap(), &mut than_da);
        println!("== {clip} {giay} s: bước | vận tốc max / p99 / p50 (cm/s) | cao vạt tb / min / max (cm) | ngang lơ lửng % | lún sâu nhất mm, số đỉnh lún | ms giải");
        a.dat_lai(&mt);
        if let Some(d) = &dump {
            ghi(format!("{d}/{bo_ten}_{clip}_{giay}_than.bin"), &than_da);
            ghi(format!("{d}/{bo_ten}_thantam.bin"), &nv.tam);
            ghi(format!("{d}/{bo_ten}_tam.bin"), &l0.tam);
            ghi(format!("{d}/{bo_ten}_{clip}_{giay}_lbs.bin"), &l0.vi_tri);
        }
        let mut lun0 = 0.0;
        for b in 0.. {
            let dep: Vec<Vec<Vec3>> = a.mo_phong.as_ref().unwrap().manh.iter().map(|m| m.1.dinh().to_vec()).collect();
            let cu: Vec<Vec<Vec3>> = a.mo_phong.as_ref().unwrap().manh.iter().map(|m| m.1.bo().mp.vai.x.clone()).collect();
            if b > 0 {
                a.buoc(&mt, DT);
            }
            let lang = a.da_lang(&mt);
            if !(b < 4 || b % 15 == 0 || lang) {
                continue;
            }
            let br = a.mo_phong.as_ref().unwrap();
            let hien = br.manh.iter().zip(&dep).flat_map(|(m, d)| m.1.dinh().iter().zip(d).map(|(p, q)| p.distance(*q) * 1e3)).fold(0.0, f32::max);
            let (mut v, mut cao, mut ngang, mut lun, mut ms) = (Vec::new(), Vec::new(), (0.0f32, 0.0f32), (0.0f32, 0), 0.0);
            for ((_, r), x0) in br.manh.iter().zip(&cu) {
                let mp = &r.bo().mp;
                v.extend(mp.vai.x.iter().zip(x0).map(|(p, q)| p.distance(*q) / DT * 100.0));
                let d = r.dinh();
                cao.extend(d.iter().zip(&r.xa_ghim).filter(|x| *x.1 > 0.12).map(|x| x.0.y * 100.0));
                for p in d {
                    let k = -br.vat.kc(*p).0 * 1e3;
                    lun = (lun.0.max(k), lun.1 + (k > 1.0) as usize);
                }
                // Tam giác proxy của vạt (không góc nào gần ghim) nằm ngang mà 5 cm ngay dưới nó không có thân.
                let ghim: std::collections::BTreeSet<u32> = mp.ghim.dinh.iter().copied().collect();
                for t in mp.proxy.tam.iter().filter(|t| t.iter().all(|i| !ghim.contains(i))) {
                    let [p, q, s] = t.map(|i| mp.vai.x[i as usize]);
                    let n = (q - p).cross(s - p);
                    let dt = n.length();
                    let tam = (p + q + s) / 3.0;
                    let do_duoi = (0..=5).any(|k| br.vat.kc(tam - Vec3::Y * 0.01 * k as f32).0 < 0.01);
                    ngang.1 += dt;
                    if n.y.abs() > 0.7 * dt && !do_duoi { ngang.0 += dt; }
                }
                ms += r.ms.0;
                assert!(r.loi.is_none(), "{:?}", r.loi);
            }
            v.sort_by(f32::total_cmp);
            let pv = |p: f32| v[((v.len() - 1) as f32 * p) as usize];
            println!("{b:4} | {:7.1} {:7.1} {:7.1} | {:6.1} {:6.1} {:6.1} | {:5.1} | {:5.1} {:4} | {ms:.1} | hiện dời {hien:.1} mm", pv(1.0), pv(0.99), pv(0.5),
                cao.iter().sum::<f32>() / cao.len() as f32, cao.iter().copied().fold(f32::MAX, f32::min), cao.iter().copied().fold(f32::MIN, f32::max), ngang.0 / ngang.1 * 100.0, lun.0, lun.1);
            if let Some(d) = &dump {
                let mut l = l0.clone();
                for (i, r) in &br.manh {
                    duoi.ghep(*i, r.dinh(), &mut l.vi_tri, &l.phap);
                }
                ghi(format!("{d}/{bo_ten}_{clip}_{giay}_l{lan}b{}.bin", if lang { "lang".into() } else { b.to_string() }), &l.vi_tri);
            }
            lun0 = if b == 0 { lun.0 } else { lun0 };
            assert!(b <= 121, "quá 2 s chưa lắng");
            if lang {
                println!("{clip} {giay} s: lắng sau {b} bước");
                assert!(ngang.0 <= NGANG / 100.0 * ngang.1, "vạt còn lơ lửng {:.1} %", ngang.0 / ngang.1 * 100.0);
                assert!(lun.0 <= lun0 + 1.0, "lún sâu hơn lúc mới đặt lại: {} / {lun0} mm", lun.0);
                let x = |a: &AoNhanh| a.mo_phong.as_ref().unwrap().manh.iter().flat_map(|m| m.1.dinh().to_vec()).collect::<Vec<Vec3>>();
                let cu = x(&a);
                a.dat_lai(&mt);
                a.buoc(&mt, DT);
                assert!(cu == x(&a), "đặt lại ở cùng tư thế mà áo dời");
                break;
            }
        }
    }
}
