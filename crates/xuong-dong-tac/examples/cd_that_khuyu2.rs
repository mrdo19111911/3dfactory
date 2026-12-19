//! CHẨN ĐOÁN DONG-8.1 sau sửa bản lề thật: `cargo run -q -p xuong-dong-tac --offline --example cd_that_khuyu2`
//!
//! Với khung giả và khung thật (hạ tay 45° và 0°), cho mỗi động tác có tay/gối: góc bẻ NGANG lớn nhất của
//! khuỷu/gối (phần quay ngoài trục bản lề n của `ban_le_that`, phải ≈ 0 khi s = 1), góc gập hình học tuyệt đối
//! min/max, và xoắn UpperArm min/max (đo `goc_khop` mặc định) so với biên bảng.
use std::path::{Path, PathBuf};
use xuong_dong::gia::khung_gia;
use xuong_dong::gioi_han::{goc_khop, goc_khop_voi, TuyChonDo};
use xuong_dong::gioi_han_bang::tra_gioi_han;
use xuong_dong::huong::{q_sang_d, xoay_nghi, TRUOC};
use xuong_dong_tac::ban_le_that::{ban_le_that, BanLeThat};
use xuong_dong_tac::dang_ky::danh_sach;
use xuong_dong_tac::kieu::{Ben, ChuyenDong, ThamSo, TenVrm, Q, V3};
use xuong_kieu::kieu::{BoKhung, TuyChonDung};
use xuong_nguon::dung::tu_newcharmorph;

fn khung_that(ha: f32) -> BoKhung {
    let goc = Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join("..").join("..");
    let goc: PathBuf = goc;
    let nv = xuong_nguon::doc_ncm::nap(&xuong_nguon::doc_ncm::tep_mac_dinh(&goc)).expect("nạp antonia_e");
    let ts = xuong_nguon::tham_so::nap(&goc.join("newcharmorph/du_lieu/tham_so_makima.json")).expect("tham số");
    tu_newcharmorph(&nv, &ts, &TuyChonDung { ha_tay_do: ha, so_xuong_moi_dinh: 0 }).expect("dựng").nv.khung
}

fn tb(ben: Ben, t: TenVrm) -> TenVrm {
    xuong_dong::tra_xuong::theo_ben(ben, t)
}

/// Quaternion thế giới (cha nghỉ) từ xoay cục bộ của xương `i`.
fn sang_tg(k: &BoKhung, i: usize, q: Q) -> Q {
    let v = xoay_nghi(k, i) * V3::new(q.x, q.y, q.z);
    Q::from_xyzw(v.x, v.y, v.z, q.w).normalize()
}

struct Tom {
    ngang: f64,
    gmin: f64,
    gmax: f64,
}

fn tom_khop(k: &BoKhung, cd: &ChuyenDong, bl: &BanLeThat, giua: usize) -> Tom {
    let mut t = Tom { ngang: 0.0, gmin: f64::MAX, gmax: f64::MIN };
    for f in 0..cd.so_khung {
        let q = sang_tg(k, giua, q_sang_d(cd.xoay[cd.o(f, giua)]));
        t.ngang = t.ngang.max(bl.goc_be_ngang(q).to_degrees());
        let g = bl.goc_sau(q).to_degrees();
        t.gmin = t.gmin.min(g);
        t.gmax = t.gmax.max(g);
    }
    t
}

fn in_khop(k: &BoKhung, cd: &ChuyenDong, ben: Ben, ba: [TenVrm; 3], toi: V3, nhan: &str) {
    let [a, b, c] = ba.map(|t| k.vrm_xuong(tb(ben, t)).expect("xương"));
    let bl = ban_le_that(k, a, b, c, toi).expect("bản lề");
    let t = tom_khop(k, cd, &bl, b);
    println!(
        "    {nhan:<6} s {:.2} g0 {:6.2}° | bẻ ngang max {:7.3}° | gập hình học {:7.2}…{:7.2}°",
        bl.s, bl.pr.g0.to_degrees(), t.ngang, t.gmin, t.gmax
    );
    let gh = tra_gioi_han(tb(ben, ba[1])).expect("bảng");
    for (ten_do, tc) in [("đo cũ", TuyChonDo::CU), ("đo hình học", TuyChonDo::HINH_HOC)] {
        let (mut gap, mut dang, mut xoan) = ((f64::MAX, f64::MIN), 0f64, 0f64);
        for f in 0..cd.so_khung {
            let g = goc_khop_voi(k, &gh, b, q_sang_d(cd.xoay[cd.o(f, b)]), tc);
            gap = (gap.0.min(g[1]), gap.1.max(g[1]));
            dang = dang.max(g[2].abs());
            xoan = xoan.max(g[0].abs());
        }
        println!(
            "           {ten_do:<12}: gập {:7.2}…{:7.2} (bảng {:?}) |dạng| max {:6.2} (bảng {:?}) |xoắn| max {:6.2}",
            gap.0, gap.1, gh.gap, dang, gh.dang, xoan
        );
    }
}

fn in_xoan(k: &BoKhung, cd: &ChuyenDong, ben: Ben) {
    let i = k.vrm_xuong(tb(ben, TenVrm::LeftUpperArm)).expect("UpperArm");
    let gh = tra_gioi_han(tb(ben, TenVrm::LeftUpperArm)).expect("bảng");
    let (mut lo, mut hi) = (f64::MAX, f64::MIN);
    for f in 0..cd.so_khung {
        let x = goc_khop(k, &gh, i, q_sang_d(cd.xoay[cd.o(f, i)]))[0];
        lo = lo.min(x);
        hi = hi.max(x);
    }
    println!("    UpperArm xoắn {lo:7.2}…{hi:7.2}° (biên bảng {:?})", gh.xoan);
}

fn chan_doan(ten_khung: &str, k: &BoKhung) {
    use TenVrm::*;
    println!("\n=== {ten_khung} ===");
    for bs in danh_sach() {
        let ten = bs.ten();
        if !["dung_nghi", "di_bo", "ngoi", "chay", "thu_bien_do"].contains(&ten) {
            continue;
        }
        let ra = match bs.sinh(k, &ThamSo::moi(30.0)) {
            Ok(r) => r,
            Err(e) => {
                println!("  {ten}: lỗi {e}");
                continue;
            }
        };
        for ben in [Ben::Trai, Ben::Phai] {
            println!("  {ten} [{ben:?}]");
            in_khop(k, &ra.cd, ben, [LeftUpperArm, LeftLowerArm, LeftHand], TRUOC, "khuỷu");
            if ten == "thu_bien_do" {
                in_khop(k, &ra.cd, ben, [LeftUpperLeg, LeftLowerLeg, LeftFoot], -TRUOC, "gối");
            }
            in_xoan(k, &ra.cd, ben);
        }
    }
}

fn main() {
    chan_doan("KHUNG GIẢ (hạt 0, có ngón)", &khung_gia(0, true, &[]));
    for ha in [45.0f32, 0.0] {
        chan_doan(&format!("KHUNG THẬT antonia_e, hạ tay {ha}°"), &khung_that(ha));
    }
}
