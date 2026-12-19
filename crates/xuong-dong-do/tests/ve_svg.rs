//! DONG-7.5: SVG người que 8 khung — XML hợp lệ (bộ kiểm cú pháp tự viết: thẻ cân bằng, thuộc tính có nháy,
//! thực thể hợp lệ, không "NaN"), < 1 MB.

use xuong_dong::gia::{con_lac_gia, khung_gia};
use xuong_dong_do::gia::ra_nghi_gia;
use xuong_dong_do::kieu::*;
use xuong_dong_do::ve_svg::{khung_deu, thoat_xml};

/// Kiểm cú pháp XML tối thiểu; Err(lý do) khi hỏng.
fn kiem_xml(s: &str) -> Result<(), String> {
    let s = s.strip_prefix("<?xml").and_then(|r| r.split_once("?>")).map_or(s, |(_, r)| r);
    let mut ngan: Vec<String> = Vec::new();
    let mut rest = s;
    let mut co_goc = false;
    while let Some(i) = rest.find(|c| c == '<' || c == '&') {
        let (truoc, sau) = rest.split_at(i);
        if !ngan.is_empty() || truoc.trim().is_empty() {
        } else {
            return Err(format!("chữ ngoài gốc: {truoc:?}"));
        }
        if sau.starts_with('&') {
            let j = sau.find(';').ok_or("thực thể không đóng")?;
            if !["&amp;", "&lt;", "&gt;", "&quot;", "&apos;"].contains(&&sau[..=j]) {
                return Err(format!("thực thể lạ {}", &sau[..=j]));
            }
            rest = &sau[j + 1..];
            continue;
        }
        let j = sau.find('>').ok_or("thẻ không đóng")?;
        let the = &sau[1..j];
        rest = &sau[j + 1..];
        if let Some(ten) = the.strip_prefix('/') {
            if ngan.pop().as_deref() != Some(ten.trim()) {
                return Err(format!("đóng sai </{ten}>"));
            }
            continue;
        }
        let tu_dong = the.ends_with('/');
        let the = the.trim_end_matches('/');
        let ten = the.split_whitespace().next().ok_or("thẻ rỗng")?.to_string();
        if the.matches('"').count() % 2 != 0 || the.contains('<') {
            return Err(format!("thuộc tính hỏng <{the}>"));
        }
        if ngan.is_empty() {
            if co_goc {
                return Err("hai phần tử gốc".into());
            }
            co_goc = true;
        }
        if !tu_dong {
            ngan.push(ten);
        }
    }
    if !ngan.is_empty() || !co_goc {
        return Err(format!("thẻ chưa đóng {ngan:?}"));
    }
    Ok(())
}

#[test]
fn tam_khung_xml_hop_le_duoi_1mb() {
    let k = khung_gia(0, true, &[]);
    let i = k.vrm_xuong(TenVrm::LeftUpperArm).unwrap();
    let cd = con_lac_gia(&k, i, 0.8, 1.0, 60, 30.0);
    let ds = khung_deu(cd.so_khung, 8);
    assert_eq!(ds, vec![0, 7, 15, 22, 30, 37, 45, 52]);
    let svg = ve_nguoi_que(&k, &cd, &ds, "con lắc <tay trái> & \"thử\"");
    println!("{} byte; {} đoạn", svg.len(), svg.matches("<line").count());
    kiem_xml(&svg).unwrap();
    assert!(svg.len() < 1 << 20 && !svg.contains("NaN") && !svg.contains("inf"));
    assert_eq!(svg.matches("<g>").count(), 8);
    assert_eq!(svg.matches("<line").count(), 8 * (k.so_xuong() - 1 + 1));
}

#[test]
fn clip_hong_van_hop_le() {
    let k = khung_gia(1, false, &[]);
    let mut ra = ra_nghi_gia(&k, 5);
    let o = ra.cd.o(2, 3);
    ra.cd.xoay[o] = glam::Quat::from_xyzw(f32::NAN, 0.0, 0.0, 1.0);
    for (cd, ds) in [(&ra.cd, khung_deu(5, 8)), (&ra_nghi_gia(&k, 0).cd, vec![]), (&ra.cd, vec![0, 99])] {
        let svg = ve_nguoi_que(&k, cd, &ds, "");
        kiem_xml(&svg).unwrap();
        assert!(!svg.contains("NaN"));
    }
    assert_eq!(khung_deu(5, 8), vec![0, 1, 2, 3, 4]);
    assert_eq!(thoat_xml("a<&>'\""), "a&lt;&amp;&gt;&apos;&quot;");
    assert!(kiem_xml("<a><b></a></b>").is_err() && kiem_xml("<a x=\"1></a>").is_err());
}
