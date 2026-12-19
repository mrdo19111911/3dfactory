//! (1) Phá thử ĐỘC LẬP bảng ngưỡng mới: hạt giống cách đều theo chỉ số tam giác (không chọn "xa chỗ xấu"), tham số riêng.
use crate::ctx::{Ca, Ctx};
use crate::cfg::{ngon, mac_dinh};
use crate::lbs;
use crate::pha::{lat_mang, mang};
use xuong_do_da::kieu::*;
use xuong_do_da::nguong::{kiem, nguong_p_o, nhan_mm, BangP};

/// Hạt giống cách đều trong danh sách tam giác của vùng, mảng `n` tam giác đủ.
fn hat_deu(ca: &Ca, n: usize, k: usize) -> Vec<usize> {
    let t = &ca.vd.tam_nhom;
    let (m, mut ra) = (t.len(), Vec::new());
    let (b, mut q) = ((m / k.max(1)).max(1), m / (2 * k.max(1)));
    while ra.len() < k && q < m {
        if mang(t, q, n).len() == n {
            ra.push(q);
        }
        q += b;
    }
    ra
}

fn ng(cx: &Ctx, ca: &Ca, b: BangP) -> Nguong {
    nhan_mm(&nguong_p_o(b, &ca.ten, &ca.vrm), cx.s)
}

/// Kết quả một dòng: số vị trí, Δ lật trung bình, (bắt, sẵn, lọt) cho bảng Cũ và Mới theo chỉ số `p`.
fn dong(cx: &Ctx, ten: &str, t: &str, v: &str, n: usize, k: usize, p: &str) {
    let ca = cx.ca(t, v);
    let g = cx.pose0(&ca);
    let (mut cu, mut mo, mut dl, mut xs) = ([0u32; 3], [0u32; 3], 0i64, 0u32);
    for h in hat_deu(&ca, n, k) {
        let x = cx.do_ca(&ca, &lat_mang(&ca, h, n));
        dl += x.cs.lat as i64 - g.cs.lat as i64;
        xs += 1;
        for (m, b) in [(&mut cu, BangP::Cu), (&mut mo, BangP::Moi)] {
            let nn = ng(cx, &ca, b);
            let tr = |c: &ChiSo| kiem(c, &nn).iter().any(|s| s.starts_with(p));
            m[match (tr(&g.cs), tr(&x.cs)) { (false, true) => 0, (true, _) => 1, _ => 2 }] += 1;
        }
    }
    println!("DO pha {ten} {t}/{v} lật {n} tam giác, {xs} vị trí, lật nền {}, Δlật TB {:.1}: CŨ bắt {} sẵn {} lọt {} | MỚI bắt {} sẵn {} lọt {}",
             g.cs.lat, dl as f64 / xs.max(1) as f64, cu[0], cu[1], cu[2], mo[0], mo[1], mo[2]);
}

#[test]
#[ignore = "nặng"]
fn k1_pha_lat() {
    let (app, phu) = (mac_dinh(), xuong_phu::chuoi::mac_dinh());
    let cx = Ctx::moi(&app, &lbs, &phu);
    for (t, v) in [("vai_90", "leftUpperArm"), ("vai_90", "rightUpperArm"), ("vai_150", "leftUpperArm"), ("vai_150", "rightUpperArm"), ("khuyu_140", "leftLowerArm"),
                   ("khuyu_140", "rightLowerArm"), ("khuyu_120", "leftLowerArm")] {
        for n in [3usize, 5, 8] {
            dong(&cx, "vai/khuyu", t, v, n, 12, "lat");
        }
    }
    let cai = Ctx::moi(&ngon(&app, true), &lbs, &phu);
    for v in ["leftThumbMetacarpal", "rightThumbMetacarpal"] {
        for n in [2usize, 3, 5, 20, 30, 40] {
            dong(&cai, "thumb.01", "nam_tay", v, n, 10, "lat");
        }
    }
    for g in ["Index", "Middle", "Ring", "Little"] {
        for s in ["left", "right"] {
            for n in [2usize, 4, 5, 6, 8] {
                dong(&cai, "gốc ngón dài (GOC_GON+CAI)", "nam_tay", &format!("{s}{g}Proximal"), n, 8, "lat");
            }
        }
    }
    let gon = Ctx::moi(&ngon(&app, false), &lbs, &phu);
    for g in ["Index", "Ring"] {
        for n in [5usize, 8] {
            dong(&gon, "gốc ngón dài (GOC_GON)", "nam_tay", &format!("left{g}Proximal"), n, 8, "lat");
        }
    }
}

#[test]
#[ignore = "nặng"]
fn k1_pha_xuyen_goi() {
    let (app, phu) = (mac_dinh(), xuong_phu::chuoi::mac_dinh());
    let cx = Ctx::moi(&app, &lbs, &phu);
    for v in ["leftLowerLeg", "rightLowerLeg"] {
        for (n, dep) in [(3usize, 4.0f32), (6, 8.0), (12, 12.0), (24, 6.0)] {
            let (d, so) = crate::pha_a::xuyen(&cx, "goi_120", v, n, dep, 6);
            crate::pha_a::dong(&mut String::new(), "", d, so, "");
            println!("DO pha xuyen goi_120/{v} mảng {n} sâu {dep} mm, {so} vị trí: CŨ bắt/sẵn/lọt {:?} | MỚI {:?}", d.cu, d.moi);
        }
    }
    // phồng/lõm ở gối 120: 5, 8, 12 mm
    for v in ["leftLowerLeg", "rightLowerLeg"] {
        for (a, p) in [(5.0f32, "loi"), (8.0, "loi"), (12.0, "loi"), (-5.0, "lom"), (-8.0, "lom")] {
            let (d, so, cuc) = crate::pha_a::phong(&cx, "goi_120", v, a, 8, p);
            println!("DO pha phong goi_120/{v} {a} mm ({p}), {so} tâm, cực trị {cuc:.2}: CŨ {:?} | MỚI {:?}", d.cu, d.moi);
        }
    }
}
