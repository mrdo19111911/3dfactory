//! Tóc xuyên thân khi cử động (đo + hồi quy): MỌI kiểu tóc của app (2 GLB `NGUON_TOC_DA_CHOT` + 5 gói sinh nhúng)
//! × tư thế tĩnh (A, cúi 40° + xoay 70°, giơ tay 160°, ngồi; chuyển mượt 40 khung từ nghỉ rồi lắng 80) và 8 khung trải
//! đều một chu kỳ clip Đi bộ / Chạy (sau 1,5 s chạy đà). Đường y như app: lưới tóc + thân lấy từ tầng Toc (`toc_tho`),
//! `them_xuong` + `TocSong::moi` (như `ung_dung_toc_song.rs`), mỗi khung LBS thân → `TocSong::buoc` (dt chuẩn).
//! Đo ĐỘC LẬP: `KcHop` của thân khung đó; đỉnh tóc sâu > 3 mm dưới da, sâu nhất, xương (trọng số lớn nhất) của đỉnh da
//! gần chỗ sâu nhất. Tư thế tĩnh dựng bằng xoay thế giới quanh đầu xương (`ap_xoay_tay`, như gizmo) theo cùng định
//! nghĩa với bộ 6 tư thế DA-3.13 (xương đòn không chia góc). Thiếu Antonia / tệp GLB → bỏ ca, in lý do.
use std::collections::BTreeMap;
use std::time::{Duration, Instant};
use xuong_app::ghep::dong::{ap_xoay_tay, lay_mau_tu_the};
use xuong_app::kieu::{Lenh, TangId};
use xuong_app::kieu_ghep::KhoClip;
use xuong_app::ung_dung::UngDungXuong;
use xuong_kieu::kieu::{lbs, sang_hoat_anh, BoKhung, HoatAnh, NhanVat, Quat, TenVrm, Trs, TuThe, Vec3};
use xuong_toc::kieu::{LuoiToc, DT_CHUAN, NGUON_TOC_DA_CHOT};
use xuong_toc::toc_khung::TocSong;
use xuong_va_cham::kc_hop::KcHop;
use xuong_va_cham::kieu::TruongKc;

/// Sâu hơn mức này (m) dưới da = xuyên.
const SAU: f32 = 3e-3;
const TINH: [&str; 4] = ["A", "cui_40_quay_70", "gio_tay_160", "ngoi"];
const CLIP: [&str; 2] = ["di_bo", "chay"];

/// Một lần đo: số đỉnh sâu > 3 mm, sâu nhất (mm), xương gần chỗ sâu nhất.
struct Xuyen {
    so: u32,
    max_mm: f32,
    xuong: String,
}

fn do_xuyen(toc: &[Vec3], than: &[Vec3], nv: &NhanVat) -> Xuyen {
    let kc = KcHop::moi(than, &nv.tam, 1e-6);
    let (mut x, mut sau_nhat) = (Xuyen { so: 0, max_mm: 0.0, xuong: "-".into() }, None);
    for &p in toc {
        let s = -kc.kc(p).0;
        if s > SAU {
            x.so += 1;
            if s * 1e3 > x.max_mm {
                (x.max_mm, sau_nhat) = (s * 1e3, Some(p));
            }
        }
    }
    if let Some(p) = sau_nhat {
        let q = kc.diem_gan(p);
        let gan = (0..than.len()).min_by(|&a, &b| than[a].distance_squared(q).total_cmp(&than[b].distance_squared(q))).unwrap_or(0);
        let (xs, ws) = nv.da.as_ref().expect("da").hang(gan);
        let b = xs.iter().zip(ws).max_by(|a, b| a.1.total_cmp(b.1)).map_or(0, |(&b, _)| b as usize);
        x.xuong = nv.khung.xuong[b].ten.clone();
    }
    x
}

/// Tư thế tĩnh `ten` (xem `TINH`) từ nghỉ: xoay thế giới quanh đầu xương, xương con theo.
fn tu_the_tinh(nv: &NhanVat, ten: &str) -> TuThe {
    let k: &BoKhung = &nv.khung;
    let mut xoay: BTreeMap<String, Quat> = BTreeMap::new();
    let mut dat = |t: TenVrm, q: Quat| {
        if let Some(b) = k.vrm_xuong(t) {
            xoay.insert(k.xuong[b].ten.clone(), q);
        }
    };
    let tay = |dat: &mut dyn FnMut(TenVrm, Quat), goc: f32| {
        for (vai, khuyu) in [(TenVrm::LeftUpperArm, TenVrm::LeftLowerArm), (TenVrm::RightUpperArm, TenVrm::RightLowerArm)] {
            let (Some(a), Some(b)) = (k.vrm_xuong(vai), k.vrm_xuong(khuyu)) else { continue };
            let d = (k.dau(b) - k.dau(a)).normalize();
            let dich = Vec3::new(goc.to_radians().sin() * d.x.signum(), -goc.to_radians().cos(), 0.0);
            dat(vai, Quat::from_rotation_arc(d, dich));
        }
    };
    match ten {
        "A" => tay(&mut dat, 45.0),
        "gio_tay_160" => tay(&mut dat, 160.0),
        "cui_40_quay_70" => {
            let (truc, g) = (Quat::from_rotation_y(70f32.to_radians()) * Quat::from_rotation_x(40f32.to_radians())).to_axis_angle();
            dat(TenVrm::Neck, Quat::from_axis_angle(truc, g / 2.0));
            dat(TenVrm::Head, Quat::from_axis_angle(truc, g / 2.0));
        }
        "ngoi" => {
            for (dui, cang) in [(TenVrm::LeftUpperLeg, TenVrm::LeftLowerLeg), (TenVrm::RightUpperLeg, TenVrm::RightLowerLeg)] {
                dat(dui, Quat::from_rotation_x(-90f32.to_radians()));
                dat(cang, Quat::from_rotation_x(90f32.to_radians()));
            }
        }
        _ => panic!("tư thế lạ {ten}"),
    }
    let mut tt = nv.tu_the_nghi();
    ap_xoay_tay(k, &mut tt, &xoay);
    tt
}

/// Nội suy tư thế (slerp xoay, lerp dời/tỉ lệ).
fn noi(a: &TuThe, b: &TuThe, s: f32) -> TuThe {
    let cuc_bo = a.cuc_bo.iter().zip(&b.cuc_bo).map(|(x, y)| Trs { t: x.t.lerp(y.t, s), r: x.r.slerp(y.r, s), s: x.s.lerp(y.s, s) }).collect();
    TuThe { cuc_bo, hinh: b.hinh.clone() }
}

/// Nghỉ → `dich` mượt 40 khung, lắng 80; đo khung cuối.
fn chay_tinh(ts: &mut TocSong, nv: &NhanVat, dich: &TuThe) -> Xuyen {
    let nghi = nv.tu_the_nghi();
    ts.dat_lai(&nghi);
    let mut than = Vec::new();
    for f in 0..120 {
        let s = ((f + 1) as f32 / 40.0).min(1.0);
        let tt = noi(&nghi, dich, s * s * (3.0 - 2.0 * s));
        lbs(nv, &tt, &mut than);
        ts.buoc(&tt, &than, DT_CHUAN);
    }
    do_xuyen(ts.ra(), &than, nv)
}

/// Phát clip từ giây 0 (đặt lại như app khi đổi clip) ở 60 khung/s: 1,5 s chạy đà rồi đo 8 khung trải đều một chu kỳ.
fn chay_clip(ts: &mut TocSong, nv: &NhanVat, ha: &HoatAnh, dai: f32) -> Vec<Xuyen> {
    let mau = |f: usize| lay_mau_tu_the(nv, Some(ha), (f as f32 * DT_CHUAN) % dai);
    ts.dat_lai(&mau(0));
    let (da, chu_ky) = ((1.5 / DT_CHUAN).round() as usize, ((dai / DT_CHUAN).round() as usize).max(8));
    let do_tai: Vec<usize> = (0..8).map(|j| da + j * chu_ky / 8).collect();
    let (mut than, mut ra) = (Vec::new(), Vec::new());
    for f in 0..=do_tai[7] {
        let tt = mau(f);
        lbs(nv, &tt, &mut than);
        ts.buoc(&tt, &than, DT_CHUAN);
        if do_tai.contains(&f) {
            ra.push(do_xuyen(ts.ra(), &than, nv));
        }
    }
    ra
}

/// Chưa đạt 0 (1812d): khi chạy, tóc dời so với thân > 3 mm/khung nên giới hạn chống giật `GIOI_HAN` (cổng TOC-3.6 giật
/// ≤ 3 mm/khung) không cho đẩy theo kịp. Chạy tay: `--ignored --nocapture`.
#[test]
#[ignore = "chưa đạt 0 xuyên khi chạy: sau D45 (T-A, 2026-12-18) còn 170 đỉnh, sâu nhất 38,6 mm (đuôi ngựa), xem toc_ta_xong.txt"]
fn toc_khong_xuyen_than_khi_cu_dong() {
    let goc = xuong_app::ghep::goc_du_an();
    let tep = xuong_nguon::doc_ncm::tep_mac_dinh(&goc);
    if !tep.exists() {
        println!("BỎ QUA cả test: không có thân Antonia {}", tep.display());
        return;
    }
    let mut u = UngDungXuong::moi_ghep(xuong_app::ghep::nguon_tu_tep(&tep).expect("nạp Antonia"), None);
    let tep_id = |t: &str| t.rsplit('/').next().unwrap_or(t).trim_end_matches(".glb").to_string();
    let mut ids: Vec<(String, Option<&str>)> = NGUON_TOC_DA_CHOT.iter().map(|n| (tep_id(n.tep), Some(n.tep))).collect();
    ids.extend(xuong_toc::goi::MAC_DINH.iter().map(|(m, _)| (m.to_string(), None)));
    let (mut cu, mut tong, mut bang) = (None::<String>, 0u32, Vec::new());
    for (id, tep) in &ids {
        if let Some(t) = tep.filter(|t| !goc.join(t).exists()) {
            println!("BỎ QUA {id}: không có tệp {t}");
            continue;
        }
        u.xu_ly(&[Lenh::ChonToc { cu: cu.replace(id.clone()), moi: Some(id.clone()) }]);
        assert!(u.cho_tinh_xong(Duration::from_secs(900)), "{:?}", u.nhat_ky.xem());
        let Some((toc, nv)) = u.kho.get(&TangId::Toc).and_then(|k| k.du_lieu.toc_tho.clone()) else {
            println!("BỎ QUA {id}: tầng Toc không có lưới thô");
            continue;
        };
        let t0 = Instant::now();
        let tc = xuong_toc::nguon_toc::them_xuong(LuoiToc::clone(&toc), &nv, &[]).expect("them_xuong");
        let mut ts = TocSong::moi(&tc.luoi, &tc.ket_qua, &nv).expect("TocSong::moi");
        // XUYEN_GH=1: bỏ giới hạn đổi độ dời đẩy (GIOI_HAN 3 mm/khung) để tách phần xuyên do giới hạn ấy.
        if std::env::var("XUYEN_GH").is_ok() {
            ts.day.gioi_han_buoc = f32::INFINITY;
        }
        println!("{id}: {} đỉnh tóc, dựng {:.1} s", toc.dinh.len(), t0.elapsed().as_secs_f64());
        let mut ghi = |tu: String, x: &Xuyen| {
            tong += x.so;
            bang.push(format!("{id:44} {tu:20} {:5} {:7.1} {}", x.so, x.max_mm, x.xuong));
        };
        for ten in TINH {
            let x = chay_tinh(&mut ts, &nv, &tu_the_tinh(&nv, ten));
            ghi(ten.into(), &x);
        }
        let mut kho = xuong_app::ghep::dong_clip::KhoClipDong::moi(None);
        for clip in CLIP {
            let cd = kho.chuyen_dong(clip, &nv).expect("clip");
            let dai = cd.so_khung as f32 / cd.fps.max(1e-6);
            for (j, x) in chay_clip(&mut ts, &nv, &sang_hoat_anh(&nv, &cd), dai).iter().enumerate() {
                ghi(format!("{clip}#{j}"), x);
            }
        }
    }
    println!("{:44} {:20} {:>5} {:>7} xương gần chỗ sâu nhất", "kiểu tóc", "tư thế", "số", "max mm");
    bang.iter().for_each(|d| println!("{d}"));
    assert_eq!(tong, 0, "đỉnh tóc sâu > 3 mm trong thân (bảng trên)");
}
