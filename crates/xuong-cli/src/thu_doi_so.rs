//! Test cho `doi_so`: mọi lệnh con và các kiểu dùng sai.

use std::path::PathBuf;

use xuong_loi::Loi;

use crate::doi_so::*;

fn pt(dong: &[&str]) -> Result<DoiSo, Loi> {
    phan_tich(&dong.iter().map(|s| s.to_string()).collect::<Vec<_>>())
}

fn lenh(dong: &[&str]) -> Lenh {
    pt(dong).unwrap().lenh
}

fn sai(dong: &[&str]) {
    assert!(matches!(pt(dong), Err(Loi::YeuCauSai(_))), "phải là lỗi dùng sai: {dong:?} → {:?}", pt(dong));
}

#[test]
fn tro_giup_va_phien_ban() {
    for d in [&["tro-giup"][..], &["--help"], &["-h"], &["chay", "gia.tao", "--help"], &["khong_co", "-h"]] {
        assert_eq!(lenh(d), Lenh::TroGiup, "{d:?}");
    }
    assert_eq!(lenh(&["--version"]), Lenh::PhienBan);
}

#[test]
fn plugin_va_lenh() {
    assert_eq!(lenh(&["plugin"]), Lenh::Plugin);
    assert_eq!(lenh(&["lenh", "gia"]), Lenh::Lenh { plugin: "gia".into(), lenh: None });
    assert_eq!(lenh(&["lenh", "gia.noi"]), Lenh::Lenh { plugin: "gia".into(), lenh: Some("noi".into()) });
    sai(&["plugin", "thua"]);
    sai(&["lenh"]);
    sai(&["lenh", "gia.", ]);
    sai(&["lenh", ".noi"]);
    sai(&["lenh", "a", "b"]);
}

#[test]
fn tuy_chon_chung_truoc_va_sau() {
    let d = pt(&["--plugins", "p", "plugin", "--json", "--viewer=v"]).unwrap();
    assert_eq!(d.chung, Chung { plugins: Some("p".into()), viewer: Some("v".into()), json: true });
    assert_eq!(d.lenh, Lenh::Plugin);
    assert_eq!(pt(&["plugin"]).unwrap().chung, Chung::default());
    sai(&["plugin", "--plugins"]);
    sai(&["plugin", "--json=1"]);
}

#[test]
fn chay_day_du() {
    let l = lenh(&[
        "chay", "gia.noi", "--vao", "a=x.txt", "--vao=b=thu muc/y.txt", "--ra", "tep=ra/z.txt", "--ts", "duoi=a=b",
        "--ts-tep", "code=ma.txt", "--ts", "rong=", "--xem", "tep",
    ]);
    let Lenh::Chay(c) = l else { panic!("{l:?}") };
    assert_eq!(c.dung, "gia.noi");
    assert_eq!(c.vao["a"], PathBuf::from("x.txt"));
    assert_eq!(c.vao["b"], PathBuf::from("thu muc/y.txt"));
    assert_eq!(c.ra["tep"], PathBuf::from("ra/z.txt"));
    assert_eq!(c.ts["duoi"], "a=b", "chỉ tách ở dấu = đầu tiên");
    assert_eq!(c.ts["rong"], "");
    assert_eq!(c.ts_tep["code"], PathBuf::from("ma.txt"));
    assert_eq!(c.xem.as_deref(), Some("tep"));
    assert_eq!(lenh(&["chay", "gia.tao"]), Lenh::Chay(DsChay { dung: "gia.tao".into(), ..Default::default() }));
}

#[test]
fn chay_gia_tri_bat_dau_bang_gach() {
    // giá trị đi sau cờ luôn thuộc về cờ đó, kể cả khi trông giống một cờ
    let Lenh::Chay(c) = lenh(&["chay", "gia.tao", "--ts", "noi_dung=--json"]) else { panic!() };
    assert_eq!(c.ts["noi_dung"], "--json");
}

#[test]
fn chay_dung_sai() {
    sai(&["chay"]);
    sai(&["chay", "gia.tao", "thua"]);
    sai(&["chay", "gia.tao", "--ts", "khong_co_dau_bang"]);
    sai(&["chay", "gia.tao", "--ts", "=x"]);
    sai(&["chay", "gia.tao", "--ts"]);
    sai(&["chay", "gia.tao", "--ts", "a=1", "--ts", "a=2"]);
    sai(&["chay", "gia.tao", "--ts", "a=1", "--ts-tep", "a=t.txt"]);
    sai(&["chay", "gia.tao", "--la", "x"]);
    sai(&["chay", "gia.tao", "--kiem"]); // cờ của lệnh `luong`
}

#[test]
fn luong_day_du() {
    let l = lenh(&["luong", "ghe.toml", "--ra", "kq", "--bien", "cao=0.45", "--bien", "mau=do", "--khong-nho", "--kiem", "--xem", "--cua-so"]);
    let Lenh::Luong(d) = l else { panic!("{l:?}") };
    assert_eq!(d.tep, PathBuf::from("ghe.toml"));
    assert_eq!(d.ra, Some(PathBuf::from("kq")));
    assert_eq!(d.bien.len(), 2);
    assert_eq!(d.bien["cao"], "0.45");
    assert!(!d.dung_nho && d.kiem && d.xem && d.cua_so);

    let Lenh::Luong(d) = lenh(&["luong", "ghe.toml"]) else { panic!() };
    assert!(d.dung_nho && !d.kiem && !d.xem && !d.cua_so && d.ra.is_none() && d.bien.is_empty());
    // `--cua-so` chỉ có ở `luong`, không nhận giá trị
    sai(&["luong", "ghe.toml", "--cua-so=1"]);
    sai(&["chay", "gia.tao", "--cua-so"]);

    // `--xem` của `luong` không nhận giá trị: từ đứng sau là đối số thừa
    sai(&["luong", "ghe.toml", "--xem", "tep"]);
    sai(&["luong"]);
    sai(&["luong", "ghe.toml", "--bien", "x"]);
    sai(&["luong", "ghe.toml", "--ts", "a=1"]);
}

#[test]
fn xem_day_du() {
    let l = lenh(&["xem", "a.glb", "--ghi-chu", "ghế thử", "--kenh", "k2", "--ten", "Ghế"]);
    assert_eq!(l, Lenh::Xem(DsXem { tep: "a.glb".into(), ghi_chu: "ghế thử".into(), kenh: "k2".into(), ten: "Ghế".into() }));
    let l = lenh(&["xem", "a.glb", "--ghi_chu=kiểu cũ"]);
    assert_eq!(l, Lenh::Xem(DsXem { tep: "a.glb".into(), ghi_chu: "kiểu cũ".into(), kenh: "hien_tai".into(), ten: String::new() }));
    sai(&["xem"]);
    sai(&["xem", "a.glb", "b.glb"]);
    sai(&["xem", "a.glb", "--kenh"]);
}

#[test]
fn thieu_hoac_la_lenh_con() {
    sai(&[]);
    sai(&["--json"]);
    sai(&["nhay_mua"]);
    sai(&["--vao", "a=b", "chay", "gia.tao"]); // cờ riêng phải đứng sau lệnh con
}
