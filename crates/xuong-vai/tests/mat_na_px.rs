//! Tập điểm ảnh THỦNG theo toạ độ (VAI-2.6): dựng lại đúng khung/phép chiếu/luật vẽ của `anh_da_lo::do_da_lo_huong`
//! (hộp bao áo + 10 % lề, `co_anh`², z-buffer, `z < sau`) nhưng trả CHỈ SỐ điểm ảnh, để so tập với tập "không ẩn".
//! thủng(A) = C có phủ mà A là nền hoặc MẶT SAU thân; C = thân đủ + áo; A = thân đã ẩn + áo.
//! Nền (không ẩn gì): A = C ⇒ thủng nền = điểm mà mặt gần nhất của C là mặt sau của thân (lỗi nền của phép đo).
use xuong_vai::kieu::Vec3;

pub type LuoiMuon<'a> = (&'a [Vec3], &'a [[u32; 3]]);

const NEN: i64 = -1;
/// Nhãn: thân mặt trước / thân mặt sau / áo.
#[derive(Clone, Copy, PartialEq)]
enum Nhan { Nen, Truoc, Sau, Ao }

struct Anh { n: usize, z: Vec<f32>, nhan: Vec<Nhan>, id: Vec<i64> }

fn ve(a: &mut Anh, khung: &([f32; 2], f32, Vec3, Vec3, Vec3), tri: [Vec3; 3], nhan: Option<Nhan>, id: i64) {
    let (goc, co, u, v, d) = *khung;
    let ch = |p: Vec3| [(p.dot(u) - goc[0]) / co, (p.dot(v) - goc[1]) / co, p.dot(d)];
    let (pa, pb, pc) = (ch(tri[0]), ch(tri[1]), ch(tri[2]));
    let dt = (pb[0] - pa[0]) * (pc[1] - pa[1]) - (pc[0] - pa[0]) * (pb[1] - pa[1]);
    if !(dt.abs() > 0.0) { return; }
    let nh = nhan.unwrap_or(if (tri[1] - tri[0]).cross(tri[2] - tri[0]).dot(d) < 0.0 { Nhan::Truoc } else { Nhan::Sau });
    let n = a.n;
    let lo = |k: usize| pa[k].min(pb[k]).min(pc[k]).floor().max(0.0) as usize;
    let hi = |k: usize| (pa[k].max(pb[k]).max(pc[k]).ceil().max(0.0) as usize).min(n);
    for y in lo(1)..hi(1) {
        for x in lo(0)..hi(0) {
            let (px, py) = (x as f32 + 0.5, y as f32 + 0.5);
            let w = |p: [f32; 3], q: [f32; 3]| ((q[0] - p[0]) * (py - p[1]) - (px - p[0]) * (q[1] - p[1])) / dt;
            let (wa, wb, wc) = (w(pb, pc), w(pc, pa), w(pa, pb));
            if wa < 0.0 || wb < 0.0 || wc < 0.0 { continue; }
            let z = wa * pa[2] + wb * pb[2] + wc * pc[2];
            let i = y * n + x;
            if z < a.z[i] { a.z[i] = z; a.nhan[i] = nh; a.id[i] = id; }
        }
    }
}

/// Tập chỉ số điểm ảnh (y·co_anh + x, tăng dần) thủng ở hướng nhìn `h` với mặt nạ `an` (rỗng = không ẩn), kèm id
/// tam giác thân gần nhất của C tại điểm đó. Áo rỗng → rỗng.
pub fn thung_tap(than: LuoiMuon, an: &[bool], ao: &[LuoiMuon], co_anh: usize, h: [f32; 3]) -> Vec<(usize, i64)> {
    let d = Vec3::from_array(h).normalize();
    let u = if d.y.abs() > 0.9 { Vec3::X } else { Vec3::Y.cross(d).normalize() };
    let v = d.cross(u);
    let (mut lo, mut hi) = ([f32::INFINITY; 2], [f32::NEG_INFINITY; 2]);
    for p in ao.iter().flat_map(|l| l.1.iter().flatten().map(|&i| l.0[i as usize])) {
        let q = [p.dot(u), p.dot(v)];
        for k in 0..2 { lo[k] = lo[k].min(q[k]); hi[k] = hi[k].max(q[k]); }
    }
    if !(hi[0] >= lo[0]) { return Vec::new(); }
    let co = (hi[0] - lo[0]).max(hi[1] - lo[1]) * 1.1 / co_anh as f32;
    let goc = [0.5 * (lo[0] + hi[0]) - 0.5 * co_anh as f32 * co, 0.5 * (lo[1] + hi[1]) - 0.5 * co_anh as f32 * co];
    let kh = (goc, co, u, v, d);
    let moi = || Anh { n: co_anh, z: vec![f32::INFINITY; co_anh * co_anh], nhan: vec![Nhan::Nen; co_anh * co_anh], id: vec![NEN; co_anh * co_anh] };
    let (mut a, mut c) = (moi(), moi());
    for (ti, t) in than.1.iter().enumerate() {
        let p = t.map(|i| than.0[i as usize]);
        if !an.get(ti).copied().unwrap_or(false) { ve(&mut a, &kh, p, None, ti as i64); }
        ve(&mut c, &kh, p, None, ti as i64);
    }
    for l in ao {
        for t in l.1 {
            let p = t.map(|i| l.0[i as usize]);
            ve(&mut a, &kh, p, Some(Nhan::Ao), NEN);
            ve(&mut c, &kh, p, Some(Nhan::Ao), NEN);
        }
    }
    (0..co_anh * co_anh)
        .filter(|&i| c.nhan[i] != Nhan::Nen && matches!(a.nhan[i], Nhan::Nen | Nhan::Sau))
        .map(|i| (i, c.id[i]))
        .collect()
}
