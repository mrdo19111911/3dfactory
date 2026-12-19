//! Test DONG-0.3: BVH giả tự nhất quán (kiểm bằng bộ đếm tối giản riêng của test, KHÔNG dùng `doc_bvh`).

use xuong_dong_nhap::gia::*;

/// (tổng số kênh, số khung khai báo, danh sách số giá trị mỗi dòng dữ liệu); lỗi → Err(dòng, lý do).
fn dem(s: &str) -> Result<(usize, usize, Vec<usize>), (usize, String)> {
    const KENH: [&str; 6] = ["Xposition", "Yposition", "Zposition", "Xrotation", "Yrotation", "Zrotation"];
    let (mut kenh, mut khung, mut mo, mut du_lieu, mut ds) = (0, 0, 0i32, false, Vec::new());
    for (i, dong) in s.lines().enumerate() {
        let so_dong = i + 1;
        let t: Vec<&str> = dong.split_whitespace().collect();
        let loi = |l: &str| Err((so_dong, l.to_string()));
        match t.first().copied() {
            _ if du_lieu => {
                if t.iter().any(|x| x.parse::<f64>().is_err()) {
                    return loi("số hỏng");
                }
                if t.len() != kenh {
                    return loi("sai số giá trị");
                }
                ds.push(t.len());
            }
            Some("{") => mo += 1,
            Some("}") => mo -= 1,
            Some("CHANNELS") => {
                let n: usize = t[1].parse().unwrap();
                if t.len() != n + 2 {
                    return loi("thiếu tên kênh");
                }
                if t[2..].iter().any(|k| !KENH.contains(k)) {
                    return loi("kênh lạ");
                }
                kenh += n;
            }
            Some("MOTION") if mo != 0 => return loi("khối chưa đóng"),
            Some("Frames:") => khung = t[1].parse().unwrap(),
            Some("Frame") => du_lieu = true,
            _ => {}
        }
    }
    Ok((kenh, khung, ds))
}

#[test]
fn bvh_hop_le_tu_nhat_quan() {
    let ds = bvh_hop_le();
    assert!(ds.len() >= 6);
    for (ten, s) in &ds {
        let (kenh, khung, dong) = dem(s).unwrap_or_else(|e| panic!("{ten}: {e:?}"));
        assert_eq!(dong.len(), khung, "{ten}: số khung");
        assert!(dong.iter().all(|&n| n == kenh), "{ten}");
        assert!(s.contains("End Site") && s.starts_with("HIERARCHY"), "{ten}");
    }
    let crlf = bvh_crlf();
    assert!(crlf.contains("\r\n") && crlf.matches('\n').count() == crlf.matches("\r\n").count());
    assert!(BVH_TAB.contains("\tOFFSET\t") && BVH_YXZ.contains("Yrotation Xrotation Zrotation"));
    assert!(BVH_NHO.contains("Zrotation Xrotation Yrotation"));
    assert!(BVH_6KENH_MOI_KHOP.matches("CHANNELS 6").count() == 2 && BVH_GOC_3KENH.contains("CHANNELS 3 Z"));
}

#[test]
fn bvh_hong_dung_dong() {
    assert!(BVH_HONG_DS.len() >= 3);
    for (ten, s, dong) in BVH_HONG_DS {
        let e = dem(s).expect_err(ten);
        assert_eq!(e.0, dong, "{ten}: {}", e.1);
        assert!(dong <= s.lines().count());
    }
}
