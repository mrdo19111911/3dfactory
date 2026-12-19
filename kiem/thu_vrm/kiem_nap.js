// Kiểm 1: nạp không lỗi, có vrm.meta, spec 1.0.
export function kiem_nap(gltf, vrm, loi_console, truoc_so_loi) {
  const ext = gltf.parser.json.extensions || {};
  const vrmc = ext.VRMC_vrm || null;
  const loi_moi = loi_console.slice(truoc_so_loi);
  const ket = {
    co_vrm: !!vrm,
    co_meta: !!(vrm && vrm.meta),
    meta_version: vrm && vrm.meta ? vrm.meta.metaVersion : null,
    ten_meta: vrm && vrm.meta ? vrm.meta.name ?? vrm.meta.title ?? null : null,
    spec_version_json: vrmc ? vrmc.specVersion : null,
    mo_rong_dung: gltf.parser.json.extensionsUsed || [],
    loi_console: loi_moi,
  };
  ket.dat = ket.co_vrm && ket.co_meta && ket.spec_version_json === '1.0' && ket.meta_version === '1' && loi_moi.length === 0;
  return ket;
}
