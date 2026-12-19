//! Kề cạnh tam giác (dùng cho đẩy áo đi bộ trên lưới thân, ghim chọn vòng kín, proxy): gom cạnh bằng SẮP XẾP
//! khoá (không HashMap), thứ tự xác định. O(m log m).

/// Khoá cạnh không hướng (đỉnh nhỏ ở 32 bit cao).
pub fn khoa_canh(a: u32, b: u32) -> u64 {
    let (x, y) = if a < b { (a, b) } else { (b, a) };
    ((x as u64) << 32) | y as u64
}

/// `ke[t][k]` = tam giác kề t qua cạnh k = (t[k], t[(k+1)%3]); `u32::MAX` = cạnh biên. Cạnh không đa tạp
/// (≥ 3 tam giác): ghép hai tam giác đầu theo thứ tự chỉ số, các tam giác còn lại coi như biên.
pub fn ke_canh(tam: &[[u32; 3]]) -> Vec<[u32; 3]> {
    let mut canh: Vec<(u64, u32)> = Vec::with_capacity(tam.len() * 3);
    for (ti, t) in tam.iter().enumerate() {
        for k in 0..3 {
            canh.push((khoa_canh(t[k], t[(k + 1) % 3]), (ti * 3 + k) as u32));
        }
    }
    canh.sort_unstable();
    let mut ke = vec![[u32::MAX; 3]; tam.len()];
    let mut i = 0;
    while i < canh.len() {
        let mut j = i + 1;
        while j < canh.len() && canh[j].0 == canh[i].0 {
            j += 1;
        }
        if j - i >= 2 {
            let (a, b) = (canh[i].1, canh[i + 1].1);
            ke[(a / 3) as usize][(a % 3) as usize] = b / 3;
            ke[(b / 3) as usize][(b % 3) as usize] = a / 3;
        }
        i = j;
    }
    ke
}

/// Danh sách cạnh không hướng (a < b), sắp tăng, không trùng.
pub fn ds_canh(tam: &[[u32; 3]]) -> Vec<(u32, u32)> {
    let mut c: Vec<(u32, u32)> =
        tam.iter().flat_map(|t| (0..3).map(move |k| (t[k].min(t[(k + 1) % 3]), t[k].max(t[(k + 1) % 3])))).collect();
    c.sort_unstable();
    c.dedup();
    c.retain(|&(a, b)| a != b);
    c
}

/// Các vòng biên (cạnh chỉ thuộc 1 tam giác), mỗi vòng là dãy đỉnh theo chiều cạnh của tam giác. Vòng bắt đầu
/// ở đỉnh nhỏ nhất chưa thăm. Biên không khép (đỉnh rẽ nhánh) → phần đi được, không đóng.
pub fn vong_bien(tam: &[[u32; 3]]) -> Vec<Vec<u32>> {
    let mut canh: Vec<(u64, u32, u32)> = Vec::with_capacity(tam.len() * 3);
    for t in tam {
        for k in 0..3 {
            let (a, b) = (t[k], t[(k + 1) % 3]);
            canh.push((khoa_canh(a, b), a, b));
        }
    }
    canh.sort_unstable();
    let mut bien: Vec<(u32, u32)> = Vec::new();
    let mut i = 0;
    while i < canh.len() {
        let mut j = i + 1;
        while j < canh.len() && canh[j].0 == canh[i].0 {
            j += 1;
        }
        if j - i == 1 && canh[i].1 != canh[i].2 {
            bien.push((canh[i].1, canh[i].2));
        }
        i = j;
    }
    bien.sort_unstable();
    let mut da_dung = vec![false; bien.len()];
    let mut vong = Vec::new();
    for s in 0..bien.len() {
        if da_dung[s] {
            continue;
        }
        let mut v = vec![bien[s].0];
        let mut e = s;
        loop {
            da_dung[e] = true;
            let tiep = bien[e].1;
            if tiep == v[0] {
                break;
            }
            v.push(tiep);
            let k = bien.partition_point(|c| c.0 < tiep);
            match (k..bien.len()).take_while(|&x| bien[x].0 == tiep).find(|&x| !da_dung[x]) {
                Some(x) => e = x,
                None => break,
            }
        }
        vong.push(v);
    }
    vong
}
