// Bắt lỗi console, lỗi toàn cục và promise bị từ chối. Phải là module nạp ĐẦU TIÊN.
export const loi_console = [];
export const canh_bao_console = [];

const chuoi = (ds) => ds.map((x) => (x && x.stack ? x.message : String(x))).join(' ');
const goc_loi = console.error.bind(console);
const goc_canh_bao = console.warn.bind(console);

console.error = (...ds) => { loi_console.push('console.error: ' + chuoi(ds)); goc_loi(...ds); };
console.warn = (...ds) => { canh_bao_console.push(chuoi(ds)); goc_canh_bao(...ds); };
window.addEventListener('error', (e) => loi_console.push('window.onerror: ' + e.message));
window.addEventListener('unhandledrejection', (e) =>
  loi_console.push('unhandledrejection: ' + (e.reason && e.reason.message ? e.reason.message : String(e.reason))));
