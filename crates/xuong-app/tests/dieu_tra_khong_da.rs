//! Điều tra (đợt 1812e, ca "nhân vật không có da" sau công cụ `hullyeah · don`): đo tệp vào / ra của công cụ bằng bộ đọc
//! GLB của app, xuất mới nhân vật mặc định rồi chạy lại công cụ, mở các tệp bằng đường "Mở…" và xem thanh / màu / tóc.
//! Chỉ IN số đo (không khẳng định); `#[ignore]` vì cần dữ liệu thật + `hullyeah.exe`. Chạy:
//! `cargo test --offline --profile thu -p xuong-app --test dieu_tra_khong_da -- --ignored --nocapture --test-threads=1`
//! Mọi tệp ghi vào `_log/dot_1812e/khong_da/`; `xuong_ra/` chỉ đọc.
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};
use xuong_app::ghep::{self, xuat::CachXuat};
use xuong_app::kieu::{Lenh, TangId};
use xuong_app::ung_dung::UngDungXuong;
use xuong_app::ung_dung_chay::{app_mac_dinh, dat_toc_mo_dau, toc_mo_dau, NGUON_MAC_DINH};

fn xuong() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn thu_muc() -> PathBuf {
    let d = xuong().join("_log/dot_1812e/khong_da");
    std::fs::create_dir_all(&d).unwrap();
    d
}

/// Số đo một tệp GLB theo `xuong_glb::kieu::doc_tep` (bộ đọc của app).
fn do_tep(nhan: &str, p: &Path) {
    let Ok(kq) = xuong_glb::kieu::doc_tep(p) else { return println!("[{nhan}] KHÔNG ĐỌC ĐƯỢC {}", p.display()) };
    let nv = &kq.nhan_vat;
    println!(
        "[{nhan}] {}: đỉnh {} tam giác {} xương {} có_da {} morph {} vật_liệu {} ảnh {} hoạt_ảnh {} cảnh_báo {:?}",
        p.display(), nv.dinh.len(), nv.tam.len(), nv.khung.so_xuong(), nv.da.is_some(), nv.hinh.len(),
        kq.vat_lieu.len(), kq.anh.len(), kq.hoat_anh.len(), kq.canh_bao
    );
}

/// Chạy `hullyeah eval` y như `plugins/hullyeah/plugin.toml` lệnh `don` (tham số mặc định).
fn chay_hullyeah(vao: &Path, ra: &Path) -> bool {
    let goc = std::env::var("XUONG_SRC").unwrap_or_else(|_| "C:/Users/Ryzen/src".into());
    let exe = PathBuf::from(goc).join("hullyeah/target/release/hullyeah.exe");
    let s = std::process::Command::new(exe)
        .args(["eval", "--in"]).arg(vao).args(["-e", "weld() | fix_normals()", "--no-strict", "--glb"]).arg(ra)
        .output();
    match s {
        Ok(o) => {
            println!("[hullyeah] {}", String::from_utf8_lossy(&o.stdout).lines().next().unwrap_or(""));
            o.status.success()
        }
        Err(e) => {
            println!("[hullyeah] không chạy được: {e}");
            false
        }
    }
}

fn cho(u: &mut UngDungXuong, han: Duration) {
    let het = Instant::now() + han;
    while u.mo_nen.dang_ban() && Instant::now() < het {
        u.nhan_mo_nen();
        std::thread::sleep(Duration::from_millis(5));
    }
    let xong = u.cho_tinh_xong(han);
    u.dong_bo_xem();
    println!("    tính xong: {xong}");
}

/// Mở `p` bằng đường "Mở…" (`mo_tep_bat_ky`) trên app giả, đọc thanh / màu / Thông tin / lỗi; rồi chọn một kiểu tóc.
fn mo_va_xem(nhan: &str, p: &Path) {
    let mut u = UngDungXuong::gia(0);
    let n0 = u.nhat_ky.so_loi();
    u.mo_tep_bat_ky(p);
    cho(&mut u, Duration::from_secs(120));
    let x = &u.xem;
    let la_vung = xuong_bang::tao_than::la_vung(&x.tao_than.thanh);
    println!(
        "[{nhan}] mở: thanh {} (xếp vùng → có mục Màu sắc: {la_vung}); Thông tin: tệp {:?} đỉnh {} tam {} xương {} trạng thái {:?}",
        x.tao_than.thanh.len(), x.thong_tin.tep, x.thong_tin.so_dinh, x.thong_tin.so_tam, x.thong_tin.so_xuong, x.thong_tin.trang_thai
    );
    let nv = u.nhan_vat_hien_tai().map(|nv| (nv.dinh.len(), nv.tam.len(), nv.khung.so_xuong(), nv.da.is_some()));
    println!("    nhân vật tầng Xuong/Dong (đỉnh, tam, xương, có_da): {nv:?}; lỗi mới: {:?}", &u.nhat_ky.xem().loi[n0..]);
    let n1 = u.nhat_ky.so_loi();
    u.xu_ly(&[Lenh::ChonToc { cu: None, moi: Some("sinh_dai_song".into()) }]);
    cho(&mut u, Duration::from_secs(60));
    let toc = u.kho.get(&TangId::Toc).map(|k| k.luoi.len());
    println!(
        "    sau chọn tóc sinh_dai_song: lưới tóc {toc:?}; trạng thái {:?}; lỗi mới: {:?}",
        u.xem.thong_tin.trang_thai, &u.nhat_ky.xem().loi[n1..]
    );
    println!("    dải trên: {:?}", u.xem_de_dung().loi_moi);
}

/// Mắt xích 2: tệp vào của lượt cuối (17:38:09, còn trên đĩa) + tệp ra chạy lại.
#[test]
#[ignore = "điều tra: cần tệp thật trong xuong_ra/ + hullyeah.exe"]
fn a_tep_vao_ra_cua_ca_that() {
    let vao = xuong().join("xuong_ra/cong_cu/_nhap/hullyeah_don/vao.glb");
    let ra = thu_muc().join("ca_that_ra.glb");
    do_tep("vào 17:38", &vao);
    if chay_hullyeah(&vao, &ra) {
        do_tep("ra chạy lại", &ra);
        mo_va_xem("ra chạy lại", &ra);
    }
}

/// Mắt xích 2 (ca lần chạy đầu): nhân vật mặc định CÒN NGUYÊN, có tóc mặc định, xuất như `luot::chuan_bi`
/// (`CachXuat { dang: glb }`, không chuyển động) → công cụ → đo. Mắt xích 3: mở tệp CÓ xương + da bằng "Mở…".
#[test]
#[ignore = "điều tra: cần Antonia thật + hullyeah.exe"]
fn b_xuat_moi_mac_dinh_roi_chay_cong_cu() {
    let goc = ghep::goc_du_an();
    let mut u = app_mac_dinh(&goc.join(NGUON_MAC_DINH));
    dat_toc_mo_dau(&mut u, toc_mo_dau(&goc));
    cho(&mut u, Duration::from_secs(300));
    println!("[mặc định] thanh {}; đỉnh {} xương {}", u.xem.tao_than.thanh.len(), u.xem.thong_tin.so_dinh, u.xem.thong_tin.so_xuong);
    let (vao, ra) = (thu_muc().join("moi_vao.glb"), thu_muc().join("moi_ra.glb"));
    let cach = CachXuat { dang: Some("glb".into()), ..CachXuat::default() };
    if let Err(e) = u.xuat_tep_voi(&vao, &cach) {
        return println!("[mới] xuất lỗi: {e:?}");
    }
    do_tep("mới vào", &vao);
    mo_va_xem("mới vào (có xương + da)", &vao);
    if chay_hullyeah(&vao, &ra) {
        do_tep("mới ra", &ra);
        mo_va_xem("mới ra", &ra);
    }
}
