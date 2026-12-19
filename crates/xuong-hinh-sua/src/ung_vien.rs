//! Danh sách ứng viên đích cho một ô: nguồn {X (LBS + phụ), CoR + phụ, DQS + phụ} × làm mượt × thổi
//! (mọi kiểu thổi đều kẹp lồi sau đó: `phong::kep_loi`).

use crate::kieu::Vec3;

/// Cách làm mượt của một ứng viên.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Muot {
    Khong,
    Laplace,
    /// Thư giãn giữ độ dài cạnh (`phong::giu_canh`), chỉ trên nguồn X.
    Canh,
}

/// Cách thổi thể tích về V/V0 = 1 (`phong::thoi`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Thoi {
    Khong,
    /// Đều theo mặt nạ (cũ) — dễ làm lồi mm.
    Deu,
    /// Bù tới mức lồi sẵn có (`phong::trong_bu` với L = lồi của lưới tắt, α ≤ 1).
    Bu,
    /// Chỉ bù chỗ lõm (`trong_bu` với L = 0): không đụng phía đã căng (cạnh/giãn).
    BuLom,
}

/// Một ứng viên: (lưới nguồn, làm mượt, thổi, tên).
pub type UngVien<'a> = (&'a [Vec3], Muot, Thoi, String);

/// Mọi ứng viên. Bỏ "X thô không thổi" (= không đổi). `canh` bật thêm X + giữ cạnh.
pub fn ung_vien<'a>(x: &'a [Vec3], nguon: &'a [(&str, Vec<Vec3>)], canh: bool) -> Vec<UngVien<'a>> {
    let mut ds = Vec::new();
    for (ten, s) in std::iter::once(("lbs", x)).chain(nguon.iter().map(|(t, v)| (*t, &v[..]))) {
        let muot: &[Muot] = if canh && ten == "lbs" { &[Muot::Khong, Muot::Laplace, Muot::Canh] } else { &[Muot::Khong, Muot::Laplace] };
        for &mu in muot {
            for th in [Thoi::Khong, Thoi::Deu, Thoi::Bu, Thoi::BuLom] {
                if ten != "lbs" || mu != Muot::Khong || th != Thoi::Khong {
                    let m = match mu {
                        Muot::Khong => "",
                        Muot::Laplace => "+muot",
                        Muot::Canh => "+canh",
                    };
                    let t = match th {
                        Thoi::Khong => "",
                        Thoi::Deu => "+thoi",
                        Thoi::Bu => "+bu",
                        Thoi::BuLom => "+bulom",
                    };
                    ds.push((s, mu, th, format!("{ten}{m}{t}")));
                }
            }
        }
    }
    ds
}
