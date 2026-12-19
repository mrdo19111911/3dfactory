// Gắn da tuyến tính (LBS) trên GPU compute (XEM-8.3). Khớp `xuong_kieu::lbs::lbs_dinh`:
//   ra[i] = Σ_j w_ij · (M[x_ij] · dinh[i])   (điểm, affine); pháp tuyến = chuẩn hoá Σ_j w_ij · (M3[x_ij] · phap[i]).
// Đỉnh có hàng da rỗng giữ nguyên (vị trí lẫn pháp tuyến). Vị trí/pháp tuyến xếp phẳng 3 số f32 mỗi đỉnh (12 byte, đúng
// kiểu bộ đệm đỉnh của bộ vẽ) nên bộ đệm kết quả dùng làm bộ đệm đỉnh được ngay, không chép.
// Phân luồng: 64 luồng/nhóm, nhóm xếp 2 chiều (chỉ số = y · (số nhóm x · 64) + x) để vượt giới hạn 65 535 nhóm/chiều.

struct Tham {
    so_dinh: u32,
    a: u32,
    b: u32,
    c: u32,
}

@group(0) @binding(0) var<uniform> tham: Tham;
@group(0) @binding(1) var<storage, read> con_tro: array<u32>;
// mỗi ảnh hưởng: (chỉ số xương, bit của trọng số f32)
@group(0) @binding(2) var<storage, read> anh_huong: array<vec2<u32>>;
@group(0) @binding(3) var<storage, read> dinh_nghi: array<f32>;
@group(0) @binding(4) var<storage, read> phap_nghi: array<f32>;
@group(0) @binding(5) var<storage, read> ma_tran: array<mat4x4<f32>>;
@group(0) @binding(6) var<storage, read_write> ra_vi_tri: array<f32>;
@group(0) @binding(7) var<storage, read_write> ra_phap: array<f32>;

@compute @workgroup_size(64)
fn gan(@builtin(global_invocation_id) g: vec3<u32>, @builtin(num_workgroups) nhom: vec3<u32>) {
    let i = g.y * (nhom.x * 64u) + g.x;
    if (i >= tham.so_dinh) {
        return;
    }
    let o = i * 3u;
    let x = vec3<f32>(dinh_nghi[o], dinh_nghi[o + 1u], dinh_nghi[o + 2u]);
    let n = vec3<f32>(phap_nghi[o], phap_nghi[o + 1u], phap_nghi[o + 2u]);
    let dau = con_tro[i];
    let cuoi = con_tro[i + 1u];
    var s = x;
    var sn = n;
    if (cuoi > dau) {
        s = vec3<f32>(0.0);
        sn = vec3<f32>(0.0);
        for (var k = dau; k < cuoi; k = k + 1u) {
            let e = anh_huong[k];
            let w = bitcast<f32>(e.y);
            let m = ma_tran[e.x];
            s = s + w * (m * vec4<f32>(x, 1.0)).xyz;
            sn = sn + w * (mat3x3<f32>(m[0].xyz, m[1].xyz, m[2].xyz) * n);
        }
        let d = dot(sn, sn);
        sn = select(n, sn * inverseSqrt(d), d > 1e-20);
    }
    ra_vi_tri[o] = s.x;
    ra_vi_tri[o + 1u] = s.y;
    ra_vi_tri[o + 2u] = s.z;
    ra_phap[o] = sn.x;
    ra_phap[o + 1u] = sn.y;
    ra_phap[o + 2u] = sn.z;
}
