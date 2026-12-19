"""Doc / ghi GLB toi gian: lay anh mau nen cua vat lieu dau tien co anh, thay anh do, dung lai BIN.
Chi doi bufferView cua anh; luoi / UV giu nguyen tung byte (cac bufferView khac chi doi offset)."""
import io, json, struct
import numpy as np
from PIL import Image


def doc(duong):
    b = open(duong, 'rb').read()
    mag, ver, dai = struct.unpack_from('<III', b, 0)
    assert mag == 0x46546C67 and dai == len(b), 'khong phai GLB'
    o, js, bin_ = 12, None, None
    while o < len(b):
        n, loai = struct.unpack_from('<II', b, o)
        d = b[o + 8:o + 8 + n]
        if loai == 0x4E4F534A:
            js = json.loads(d.decode('utf-8'))
        elif loai == 0x004E4942:
            bin_ = d
        o += 8 + n
    return js, bin_


def chi_so_anh(js):
    """(chi so image, chi so bufferView) cua anh baseColor dau tien (nhu app: vat lieu dau co anh_mau)."""
    for m in js.get('materials', []):
        t = m.get('pbrMetallicRoughness', {}).get('baseColorTexture')
        if t is not None:
            img = js['textures'][t['index']]['source']
            return img, js['images'][img]['bufferView']
    raise ValueError('khong co anh mau')


def doc_anh(js, bin_):
    _, bv = chi_so_anh(js)
    v = js['bufferViews'][bv]
    o = v.get('byteOffset', 0)
    raw = bin_[o:o + v['byteLength']]
    im = Image.open(io.BytesIO(raw))
    return np.asarray(im.convert('RGBA')).copy(), im.mode, raw


def ghi(duong, js, bin_, rgba):
    """Ghi GLB moi voi anh mau = rgba (uint8 HxWx4, PNG)."""
    js = json.loads(json.dumps(js))
    img, bvi = chi_so_anh(js)
    s = io.BytesIO()
    Image.fromarray(rgba, 'RGBA').save(s, 'PNG', compress_level=6)
    moi = s.getvalue()
    js['images'][img]['mimeType'] = 'image/png'
    # dung lai BIN: chep lan luot tung bufferView theo thu tu offset cu, can 4 byte
    bvs = js['bufferViews']
    thu_tu = sorted(range(len(bvs)), key=lambda i: bvs[i].get('byteOffset', 0))
    ra = bytearray()
    for i in thu_tu:
        v = bvs[i]
        assert v.get('buffer', 0) == 0
        d = moi if i == bvi else bin_[v.get('byteOffset', 0):v.get('byteOffset', 0) + v['byteLength']]
        while len(ra) % 4:
            ra.append(0)
        v['byteOffset'] = len(ra)
        v['byteLength'] = len(d)
        ra += d
    while len(ra) % 4:
        ra.append(0)
    js['buffers'][0]['byteLength'] = len(ra)
    jb = json.dumps(js, separators=(',', ':')).encode('utf-8')
    jb += b' ' * ((4 - len(jb) % 4) % 4)
    tong = 12 + 8 + len(jb) + 8 + len(ra)
    with open(duong, 'wb') as f:
        f.write(struct.pack('<III', 0x46546C67, 2, tong))
        f.write(struct.pack('<II', len(jb), 0x4E4F534A) + jb)
        f.write(struct.pack('<II', len(ra), 0x004E4942) + bytes(ra))


def kiem_giu_luoi(js_a, bin_a, js_b, bin_b):
    """So moi bufferView tru anh: phai giong tung byte. Tra so bufferView da so."""
    _, bva = chi_so_anh(js_a)
    n = 0
    for i, (va, vb) in enumerate(zip(js_a['bufferViews'], js_b['bufferViews'])):
        if i == bva:
            continue
        da = bin_a[va.get('byteOffset', 0):va.get('byteOffset', 0) + va['byteLength']]
        db = bin_b[vb.get('byteOffset', 0):vb.get('byteOffset', 0) + vb['byteLength']]
        assert da == db, 'bufferView %d khac' % i
        n += 1
    assert js_a['accessors'] == js_b['accessors'] and js_a['meshes'] == js_b['meshes']
    return n
