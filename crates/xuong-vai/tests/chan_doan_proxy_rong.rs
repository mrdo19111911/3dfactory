//! Vòng 2 (`_thu/vai/vong_2/thiet_ke.md` §1, cuối): tìm gốc giãn PROXY mảnh rộng (bo_cong_so LowerBody xổm 15,5 %).
//! Thước proxy = max (l − l0)/l0 trên `mp.keo` sau `buoc` (`do_vai`). Mỗi khung: 10 cạnh proxy tệ nhất với l0, giãn,
//! w hiệu dụng hai đầu (ghim cứng → 0, như `BoGiai::chuan_bi`), vỏ (thành phần liên thông tam giác proxy) của từng
//! ghim hoặc "tự do", rồi PHÁT LẠI `gioi_han_gian` 4 % trên bản sao x (số lượt trả về, giãn còn lại). Giả thuyết:
//! - H1: cạnh vượt có wa + wb = 0 (hai ghim cứng, bỏ qua trong `gioi_han_gian`), nhất là hai vỏ khác nhau;
//! - H2: phát lại chạy hết `LUOT_GIOI_HAN` mà còn vượt ở cạnh có w > 0 (không hội tụ);
//! - H3: phát lại hội tụ ngay (≤ 2 lượt) mà trạng thái cuối khung vẫn vượt ở cạnh w > 0 → bị đổi SAU giới hạn.
//! Chọn: `CD_BO` (bo_cong_so), `CD_MANH` (LowerBody), `CD_TU_THE` (squat). Thiếu thân A/bộ đồ → ĐỎ "THIẾU DỮ LIỆU"
//! (bỏ qua có chủ ý: `XUONG_CHO_THIEU_THAN_A=1`). Chạy:
//! `cargo test --release --offline -p xuong-vai --test chan_doan_proxy_rong -- --ignored --nocapture`.

mod chung_that;
mod chung_vua;

use chung_that::bo::{RONG_CHUYEN, RONG_LANG};
use chung_that::kho::KhoThat;
use chung_that::rong::RongGoc;
use chung_that::tu_the::{khung_chuyen, than_va_ma_tran};
use chung_that::DT;
use chung_vua::{bat_buoc, mac};
use xuong_pbd::buoc_phu::{gioi_han_gian, LUOT_GIOI_HAN};
use xuong_pbd::nhan::GoiKeo;
use xuong_va_cham::kc_luoi::KcLuoi;
use xuong_vai::kieu::{LoaiManh, Vec3};
use xuong_vai::kieu_rong::BoMoPhongRong;
use xuong_vai::phan_loai_manh::phan_loai_bo;
use xuong_vai::vua_dang::{vua_dang_do, ThamSoVua};

const GIOI: f32 = 0.04;
const NGUONG: f32 = 0.05;

fn env(k: &str, mac_dinh: &str) -> String {
    std::env::var(k).unwrap_or_else(|_| mac_dinh.into())
}

/// Mã vỏ (gốc hợp-tìm theo tam giác proxy) mỗi đỉnh.
fn vo(n: usize, tam: &[[u32; 3]]) -> Vec<u32> {
    let mut c: Vec<u32> = (0..n as u32).collect();
    fn re(c: &mut [u32], mut x: u32) -> u32 {
        while c[x as usize] != x {
            (c[x as usize], x) = (c[c[x as usize] as usize], c[c[x as usize] as usize]);
        }
        x
    }
    for t in tam.iter().filter(|t| t.iter().all(|&v| (v as usize) < n)) {
        for k in 1..3 {
            let (a, b) = (re(&mut c, t[0]), re(&mut c, t[k]));
            c[a.max(b) as usize] = a.min(b);
        }
    }
    (0..n as u32).map(|i| re(&mut c, i)).collect()
}

/// Tổng hợp qua khung: (max giãn, khung) theo nhóm cạnh vượt: hai ghim cùng vỏ / hai ghim khác vỏ / một ghim / tự do;
/// max lượt phát lại; max giãn còn lại sau phát lại ở cạnh w > 0; số khung phát lại hội tụ ngay mà còn vượt.
#[derive(Default)]
struct TongHop {
    nhom: [(f32, u32); 4],
    luot_max: u32,
    con_lai_w: f32,
    khung_h3: u32,
    khung_h2: u32,
}

#[test]
#[ignore = "chẩn đoán vòng 2: --release --test chan_doan_proxy_rong -- --ignored --nocapture"]
fn chan_doan_proxy_rong() {
    let Some(t) = chung_that::than_hoac_bo_qua() else { return };
    let (bo_ten, manh_loc, tt_ten) = (env("CD_BO", "bo_cong_so"), env("CD_MANH", "LowerBody"), env("CD_TU_THE", "squat"));
    let kho = KhoThat::mo();
    let Some(bo_ten) = bat_buoc(kho.ten().into_iter().find(|b| *b == bo_ten), &format!("bộ {bo_ten} trong nap_kho")) else { return };
    let (nv, than) = (&t.nv, mac(&t.nv));
    let (mut b, cao) = kho.nap(&bo_ten).unwrap_or_else(|e| panic!("THIẾU DỮ LIỆU: nạp {bo_ten}: {e}"));
    phan_loai_bo(&mut b, &than, &t.kc, &[]);
    let (moi, _) = vua_dang_do(&b, &than, &t.kc, &ThamSoVua { cao_nguon: cao, ..Default::default() });
    let m = moi.manh.iter().find(|m| m.loai == LoaiManh::Rong && m.ten.contains(&manh_loc));
    let Some(m) = bat_buoc(m, &format!("mảnh rộng chứa '{manh_loc}' trong {bo_ten}")) else { return };
    let den = t.tu_the.iter().find(|(n, _)| *n == tt_ten).map(|x| &x.1);
    let Some(den) = bat_buoc(den, &format!("tư thế {tt_ten}")) else { return };
    let g = RongGoc::moi(m, &than);
    assert!(g.loi.is_none(), "khởi tạo {}: {:?}", m.ten, g.loi);
    let mut bo = BoMoPhongRong::tu_mp(g.mp0.clone(), 0);
    let ma_vo = vo(bo.mp.proxy.dinh.len(), &bo.mp.proxy.tam);
    println!("== {bo_ten} / {} / {tt_ten}: proxy {} đỉnh, {} cạnh kéo, {} vỏ", m.ten, bo.mp.vai.x.len(), bo.mp.keo.len(),
        { let mut v = ma_vo.clone(); (v.sort_unstable(), v.dedup()); v.len() });
    let (mut tm, mut mt, mut th) = (Vec::new(), Vec::new(), TongHop::default());
    for f in 1..=(RONG_CHUYEN + RONG_LANG) as u32 {
        than_va_ma_tran(nv, &khung_chuyen(&t.nghi, den, (f as usize).min(RONG_CHUYEN), RONG_CHUYEN), &mut tm, &mut mt);
        let kc = KcLuoi::moi(&tm, &nv.tam);
        bo.buoc(&tm, &nv.tam, &kc, DT).expect("bước");
        khung(f, &bo, &ma_vo, &mut th);
    }
    let ten = ["hai ghim cùng vỏ", "hai ghim KHÁC vỏ", "một ghim", "tự do"];
    println!("TỔNG (cạnh vượt {:.0} %, max qua khung):", NGUONG * 100.0);
    for (k, (gm, f)) in th.nhom.iter().enumerate() {
        println!("   {:>16}: max giãn {:.1} % (khung {f})", ten[k], gm * 100.0);
    }
    println!("   phát lại gioi_han_gian {:.0} %: max {} lượt (trần {LUOT_GIOI_HAN}), giãn còn lại ở cạnh w > 0 max {:.2} %, khung hết trần {} , khung hội tụ ≤ 2 lượt mà còn vượt {}",
        GIOI * 100.0, th.luot_max, th.con_lai_w * 100.0, th.khung_h2, th.khung_h3);
    let co = |v: f32| if v > NGUONG { "ĐÚNG" } else { "sai" };
    println!("KẾT LUẬN: H1 khác vỏ {} ({:.1} %), cạnh hai ghim cứng CÙNG vỏ {} ({:.1} %); H2 {} ({} khung hết trần); H3 {} ({} khung)",
        co(th.nhom[1].0), th.nhom[1].0 * 100.0, co(th.nhom[0].0), th.nhom[0].0 * 100.0,
        if th.khung_h2 > 0 { "ĐÚNG" } else { "sai" }, th.khung_h2, if th.khung_h3 > 0 { "ĐÚNG" } else { "sai" }, th.khung_h3);
}

/// Đo một khung (xem đầu tệp) và in 10 cạnh tệ nhất.
fn khung(f: u32, bo: &BoMoPhongRong, ma_vo: &[u32], th: &mut TongHop) {
    let (mp, x) = (&bo.mp, &bo.mp.vai.x);
    let mut w: Vec<f32> = mp.vai.w.clone();
    let mut ghim: Vec<Option<(bool, Vec3)>> = vec![None; x.len()];
    for gh in bo.ghim.iter().filter(|gh| (gh.dinh as usize) < x.len()) {
        ghim[gh.dinh as usize] = Some((gh.mem == 0.0, gh.dich));
        if gh.mem == 0.0 {
            w[gh.dinh as usize] = 0.0;
        }
    }
    let gian = |p: &[Vec3], a: u32, b: u32, l0: f32| (p[a as usize].distance(p[b as usize]) - l0) / l0;
    let mut ds: Vec<(f32, usize)> = mp.keo.iter().enumerate().filter(|(_, r)| r.l0 > 0.0).map(|(k, r)| (gian(x, r.a, r.b, r.l0), k)).collect();
    ds.sort_by(|p, q| q.0.total_cmp(&p.0).then(p.1.cmp(&q.1)));
    let goi: Vec<GoiKeo> = mp.keo.iter().map(|r| GoiKeo { a: r.a, b: r.b, l0: r.l0, wa: w[r.a as usize], wb: w[r.b as usize], alpha: 0.0, nghich_mau: 1.0 }).collect();
    let mut sao = x.clone();
    let luot = gioi_han_gian(&mut sao, &goi, GIOI);
    let con_lai_w = mp.keo.iter().filter(|r| r.l0 > 0.0 && w[r.a as usize] + w[r.b as usize] > 0.0).map(|r| gian(&sao, r.a, r.b, r.l0)).fold(0.0f32, f32::max);
    for &(gm, k) in ds.iter().take_while(|d| d.0 > NGUONG) {
        let r = &mp.keo[k];
        let (ga, gb) = (ghim[r.a as usize].filter(|g| g.0), ghim[r.b as usize].filter(|g| g.0));
        let nhom = match (ga, gb) {
            (Some(_), Some(_)) if ma_vo[r.a as usize] == ma_vo[r.b as usize] => 0,
            (Some(_), Some(_)) => 1,
            (Some(_), None) | (None, Some(_)) => 2,
            _ => 3,
        };
        if gm > th.nhom[nhom].0 {
            th.nhom[nhom] = (gm, f);
        }
    }
    th.luot_max = th.luot_max.max(luot);
    th.con_lai_w = th.con_lai_w.max(con_lai_w);
    let vuot_w = ds.iter().any(|&(gm, k)| gm > GIOI + 0.005 && w[mp.keo[k].a as usize] + w[mp.keo[k].b as usize] > 0.0);
    th.khung_h2 += (luot >= LUOT_GIOI_HAN && con_lai_w > GIOI + 0.005) as u32;
    th.khung_h3 += (luot <= 2 && vuot_w) as u32;
    let Some(&(gmax, _)) = ds.first() else { return };
    if gmax <= NGUONG && f % 10 != 0 {
        return;
    }
    println!("-- khung {f}: proxy max {:.1} %, {} cạnh > {:.0} %, phát lại {luot} lượt → còn {:.2} % (cạnh w > 0)", gmax * 100.0,
        ds.iter().filter(|d| d.0 > NGUONG).count(), NGUONG * 100.0, con_lai_w * 100.0);
    let mo_ta = |i: u32| match ghim[i as usize] {
        Some((true, _)) => format!("ghim cứng vỏ {}", ma_vo[i as usize]),
        Some((false, _)) => format!("ghim mềm vỏ {}", ma_vo[i as usize]),
        None => "tự do".into(),
    };
    for &(gm, k) in ds.iter().take(10).filter(|d| d.0 > NGUONG) {
        let r = &mp.keo[k];
        let dich = match (ghim[r.a as usize], ghim[r.b as usize]) {
            (Some((true, da)), Some((true, db))) => {
                let v = ma_vo[r.a as usize];
                let so_dinh = ma_vo.iter().filter(|&&m| m == v).count();
                let so_ghim = (0..x.len()).filter(|&i| ma_vo[i] == v && ghim[i].is_some_and(|g| g.0)).count();
                format!(" | |đích a−b|/l0 − 1 = {:.1} % | vỏ {so_dinh} đỉnh, {so_ghim} ghim cứng", (da.distance(db) - r.l0) / r.l0 * 100.0)
            }
            _ => String::new(),
        };
        println!("     cạnh {}–{}: l0 {:.2} mm, giãn {:.1} %, w {:.3}/{:.3}, {} / {}{dich}", r.a, r.b, r.l0 * 1e3, gm * 100.0,
            w[r.a as usize], w[r.b as usize], mo_ta(r.a), mo_ta(r.b));
    }
}
