//! Một lượt chia: chọn + đóng (`chon.rs`) → tạo đỉnh mới, đóng băng danh sách đặt đỉnh → đặt đỉnh → chia 4 / chia 2.
use crate::chon::Luot;
use crate::han::KHONG;
use crate::kieu::{BangChia, ThamSo};
use glam::Vec3;

/// Lưới đang chia: bảng (tam/goc = lưới hiện tại) và vị trí mọi đỉnh.
pub(crate) struct Luoi {
    pub b: BangChia,
    pub pos: Vec<Vec3>,
    /// Tam giác sinh từ phép chia 2 (hoặc chia 4 của tam giác như thế): có cạnh bị dấu thì phải chia 4.
    pub xanh: Vec<bool>,
}

fn canh_that(tam: &[[u32; 3]], e: u32) -> (u32, u32) {
    let (t, k) = (e as usize / 3, e as usize % 3);
    let (a, b) = (tam[t][k], tam[t][(k + 1) % 3]);
    (a.min(b), a.max(b))
}

/// Phần thêm vào bảng sau một lượt (+ bộ nhớ tạm của lượt).
#[derive(Default)]
struct Them {
    cha: Vec<[u32; 2]>,
    han: Vec<u32>,
    ds: Vec<u32>,
    ds_dau: Vec<u32>,
    ds_cua: Vec<u32>,
    tam_dong: Vec<[u32; 3]>,
    /// Số thứ tự trong `tam_dong` của mỗi tam giác lưới lượt này.
    so_dong: Vec<u32>,
    /// Danh sách mới nhất của mỗi đỉnh hàn: (id, đầu, cuối trong `ds` của lượt).
    cuoi: Vec<[u32; 3]>,
}

/// Danh sách đặt đỉnh của đầu `dinh` trên cạnh mềm g; giống hệt danh sách mới nhất của cùng đỉnh thì dùng lại.
fn ds_dinh(lu: &Luot, g: usize, dinh: u32, b: &BangChia, them: &mut Them) -> u32 {
    let dau = them.ds.len();
    for f in lu.loc(dinh, g) {
        if them.so_dong[f as usize] == KHONG {
            them.so_dong[f as usize] = (b.tam_dong.len() + them.tam_dong.len()) as u32;
            them.tam_dong.push(lu.tam[f as usize]);
        }
        them.ds.push(them.so_dong[f as usize]);
    }
    let [id, s, e] = them.cuoi[dinh as usize];
    if id != KHONG && them.ds[s as usize..e as usize] == them.ds[dau..] {
        them.ds.truncate(dau);
        return id;
    }
    let id = (b.ds_dau.len() - 1 + them.ds_dau.len()) as u32;
    them.ds_dau.push((b.ds.len() + them.ds.len()) as u32);
    them.cuoi[dinh as usize] = [id, dau as u32, them.ds.len() as u32];
    id
}

/// Đỉnh mới: mỗi cạnh thật (chưa hàn) trên cạnh đã hàn được dấu một đỉnh; đỉnh đầu của nhóm là đại diện.
/// Mọi đỉnh của nhóm dùng chung danh sách đặt đỉnh (cạnh mềm). Trả `moi[mục]` = đỉnh mới trên mục cạnh đó.
fn tao_dinh(lu: &Luot, dau: &[bool], b: &BangChia, them: &mut Them) -> Vec<u32> {
    let v0 = lu.pos.len() as u32;
    let mut moi = vec![KHONG; lu.tam.len() * 3];
    them.so_dong = vec![KHONG; lu.tam.len()];
    them.cuoi = vec![[KHONG; 3]; lu.pos.len()];
    for g in (0..lu.c.so_nhom()).filter(|&g| dau[g]) {
        let mu = lu.c.muc(g);
        let dai_dien = v0 + them.cha.len() as u32;
        let (a, c) = lu.dau_cuoi(g);
        let ds = if lu.nc[g] != Vec3::ZERO { [a, c].map(|d| ds_dinh(lu, g, d, b, them)) } else { [KHONG; 2] };
        for (i, &e) in mu.iter().enumerate() {
            let cap = canh_that(lu.tam, e);
            if let Some(&e2) = mu[..i].iter().find(|&&e2| canh_that(lu.tam, e2) == cap) {
                moi[e as usize] = moi[e2 as usize];
                continue;
            }
            moi[e as usize] = v0 + them.cha.len() as u32;
            them.cha.push([cap.0, cap.1]);
            them.han.push(dai_dien);
            them.ds_cua.extend(ds);
        }
    }
    moi
}

/// Chạy một lượt. Trả `false` (lưới không đổi) nếu không có gì để chia hoặc vượt `tam_toi_da`.
pub(crate) fn mot_luot(l: &mut Luoi, ts: &ThamSo) -> bool {
    let lu = Luot::dung(&l.b.tam, &l.pos, &l.b.han, ts);
    let dau = lu.danh_dau(&l.xanh, ts);
    let c = &lu.c;
    let dau_muc = |e: usize| c.cua[e] != KHONG && dau[c.cua[e] as usize];
    let so_tam = l.b.tam.len();
    let them_tam: usize = (0..so_tam)
        .map(|t| match (0..3).filter(|&k| dau_muc(t * 3 + k)).count() {
            3 => 3,
            1 => 1,
            _ => 0,
        })
        .sum();
    if them_tam == 0 {
        return false;
    }
    if so_tam + them_tam > ts.tam_toi_da {
        l.b.cham_tran = true;
        return false;
    }
    let mut them = Them::default();
    let moi = tao_dinh(&lu, &dau, &l.b, &mut them);
    let mut tam = Vec::with_capacity(so_tam + them_tam);
    let mut goc = Vec::with_capacity(so_tam + them_tam);
    let mut xanh = Vec::with_capacity(so_tam + them_tam);
    for (t, &[a, b, cc]) in l.b.tam.iter().enumerate() {
        let mk = [0, 1, 2].map(|k| if dau_muc(t * 3 + k) { moi[t * 3 + k] } else { KHONG });
        let n = mk.iter().filter(|&&x| x != KHONG).count();
        if n == 3 {
            let [x, y, z] = mk;
            tam.extend([[a, x, z], [x, b, y], [z, y, cc], [x, y, z]]);
        } else if n == 1 {
            let k = mk.iter().position(|&x| x != KHONG).unwrap_or(0);
            let m = [a, b, cc];
            let (p, q, r) = (m[k], m[(k + 1) % 3], m[(k + 2) % 3]);
            tam.extend([[p, mk[k], r], [mk[k], q, r]]);
        } else {
            tam.push([a, b, cc]);
        }
        goc.resize(tam.len(), l.b.goc[t]);
        xanh.resize(tam.len(), n == 1 || l.xanh[t]);
    }
    drop(lu);
    let b = &mut l.b;
    b.cha.extend(them.cha);
    b.han.extend(them.han);
    b.ds.extend(them.ds);
    b.ds_dau.extend(them.ds_dau);
    b.ds_cua.extend(them.ds_cua);
    b.tam_dong.extend(them.tam_dong);
    b.luot.push([b.han.len() as u32, b.tam_dong.len() as u32, b.ds_dau.len() as u32 - 1]);
    l.pos.resize(b.han.len(), Vec3::ZERO);
    b.dat_luot(b.luot.len() - 1, &mut l.pos, &mut Vec::new(), 0);
    (b.tam, b.goc, l.xanh) = (tam, goc, xanh);
    true
}
