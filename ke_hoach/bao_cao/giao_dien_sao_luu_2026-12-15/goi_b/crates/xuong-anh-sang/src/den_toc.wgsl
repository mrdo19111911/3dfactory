fn den_toc(i: u32, p: vec3<f32>, n: vec3<f32>) -> TiaDen {
    let d = anh_sang.den[i];
    var t: TiaDen;
    t.l = d.vt.xyz;
    t.e = d.mau.rgb;
    if (d.vt.w > 0.5) {
        let v = d.vt.xyz - p;
        let d2 = max(dot(v, v), 1e-4);
        t.l = v * inverseSqrt(d2);
        t.e = t.e / d2;
    }
    if (d.mau.w > 0.5) {
        t.e = t.e * mix(LOT_SANG, 1.0, he_so_bong(p + t.l * DAY_LOP, n, t.l));
    }
    return t;
}
