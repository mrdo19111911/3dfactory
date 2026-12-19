//! KIEM-1.10 trên dữ liệu THẬT (chỉ đọc): thư mục `xuong/kiem/bien_ban` (~270 file do nhiều tay viết) và
//! bảng `ke_hoach/CHECKLIST.md`. Không panic; đếm file đọc được/hỏng; hỏng thì có tên file.

use std::path::Path;
use std::time::Instant;

use xuong_kiem::{bien_ban, cong, doi_chieu};

fn goc_xuong() -> std::path::PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

#[test]
fn doc_thu_muc_bien_ban_that() {
    let thu_muc = goc_xuong().join("kiem").join("bien_ban");
    let dem_tep = std::fs::read_dir(&thu_muc)
        .unwrap()
        .filter_map(|m| m.ok().map(|m| m.path()))
        .filter(|p| p.extension().is_some_and(|e| e == "toml") && !p.file_name().unwrap().to_string_lossy().starts_with('_'))
        .count();
    let t = Instant::now();
    let d = bien_ban::doc_tat_ca(&thu_muc).unwrap();
    let giay = t.elapsed().as_secs_f64();
    println!("DO so_bien_ban={}", d.ds.len());
    println!("DO so_hong={}", d.hong.len());
    println!("DO bien_ban_doc_giay={giay:.3}");
    for (tep, ly_do) in &d.hong {
        println!("HONG {tep}: {}", ly_do.lines().next().unwrap_or(""));
    }
    assert_eq!(d.so_tep, dem_tep);
    assert_eq!(d.ds.len() + d.hong.len(), dem_tep, "mỗi file hoặc đọc được hoặc báo hỏng, không mất file");
    assert!(d.hong.iter().all(|(t, l)| t.ends_with(".toml") && !l.is_empty()));
    assert!(d.ds.iter().all(|b| !b.id.is_empty()));
    // Bảng và tóm tắt dựng được.
    let tep = cong::doc_thu_muc(&goc_xuong().join("kiem").join("cong")).unwrap();
    let tt = bien_ban::tom_tat(&d.ds, &tep);
    println!("DO so_id_xong={}", tt.xong.len());
    println!("DO so_id_dang={}", tt.dang.len());
    println!("DO so_id_chua={}", tt.chua.len());
    let bang = bien_ban::in_bang(&d);
    assert!(bang.lines().count() > d.ds.len());
    assert!(bien_ban::in_tom_tat(&tt).contains("XONG ("));
}

#[test]
fn doi_chieu_checklist_that_khong_panic() {
    let g = goc_xuong();
    let chuoi = std::fs::read_to_string(g.join("ke_hoach").join("CHECKLIST.md")).unwrap();
    let muc = doi_chieu::doc_checklist(&chuoi);
    assert!(muc.len() > 100, "bảng checklist phải đọc được > 100 ID, có {}", muc.len());
    let tep = cong::doc_thu_muc(&g.join("kiem").join("cong")).unwrap();
    let bb = bien_ban::doc_tat_ca(&g.join("kiem").join("bien_ban")).unwrap();
    let kq = doi_chieu::doi_chieu(&muc, &tep, &bb.ds);
    println!("DO checklist_so_id={}", kq.so_id);
    println!("DO checklist_thieu_cong={}", kq.thieu_cong.len());
    println!("DO checklist_thieu_ca_hai={}", kq.thieu_ca_hai.len());
    println!("{}", doi_chieu::in_doi_chieu(&kq, false));
    assert_eq!(kq.so_id, muc.iter().filter(|m| !m.bo).count());
    assert!(kq.thieu_ca_hai.len() <= kq.thieu_cong.len());
}

#[test]
fn bin_bien_ban_va_doi_chieu_ma_thoat() {
    let g = goc_xuong();
    let chay = |args: &[&str]| {
        let r = std::process::Command::new(env!("CARGO_BIN_EXE_xuong-kiem")).args(args).arg("--goc").arg(&g).output().unwrap();
        (r.status.code(), String::from_utf8_lossy(&r.stdout).into_owned())
    };
    let (ma, ra) = chay(&["bien-ban", "--gon"]);
    assert_eq!(ma, Some(0));
    assert!(ra.contains("XONG (") && ra.contains("ĐANG ("), "{ra}");
    let (ma, ra) = chay(&["bien-ban"]);
    assert_eq!(ma, Some(0));
    assert!(ra.starts_with("ID") && ra.contains(" | kết luận | ngày") && ra.contains("LOI-0.1"));
    // Bảng thật: còn ID thiếu → mã 1 kèm "THIẾU ("; đã đủ hết → mã 0 (dữ liệu thật đổi theo thời gian).
    for co in [&["doi-chieu"][..], &["doi-chieu", "--chi-cong"][..]] {
        let (ma, ra) = chay(co);
        assert!(matches!(ma, Some(0) | Some(1)), "{ra}");
        assert_eq!(ma == Some(1), !ra.contains("THIẾU (0)"), "{ra}");
    }
    // Checklist giả không thiếu gì → mã 0.
    let dir = std::env::temp_dir().join(format!("xuong_kiem_doi_chieu_{}", std::process::id()));
    std::fs::create_dir_all(dir.join("ke_hoach")).unwrap();
    std::fs::write(dir.join("ke_hoach/CHECKLIST.md"), "| ID | x |\n|---|---|\n| GIA-1 | a |\n").unwrap();
    std::fs::create_dir_all(dir.join("kiem/cong")).unwrap();
    std::fs::write(dir.join("kiem/cong/g.toml"), "[[cong]]\nid = \"GIA-1\"\nlenh = [\"x\"]\ndoc = \"ma_thoat\"\n").unwrap();
    let r = std::process::Command::new(env!("CARGO_BIN_EXE_xuong-kiem")).args(["doi-chieu", "--chi-cong", "--goc"]).arg(&dir).output().unwrap();
    assert_eq!(r.status.code(), Some(0), "{}", String::from_utf8_lossy(&r.stdout));
}
