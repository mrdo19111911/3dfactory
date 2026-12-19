"""Xuất Suzanne tam giác hoá + tiếp tuyến MikkTSpace của Blender ra văn bản, đổi sang trục/UV glTF.
blender -b --factory-startup --python xuat_mikk.py -- <out.txt>"""
import sys, bpy, bmesh

out = sys.argv[sys.argv.index('--') + 1]
bpy.ops.mesh.primitive_monkey_add(calc_uvs=True)
ob = bpy.context.active_object
me = ob.data
bm = bmesh.new(); bm.from_mesh(me)
bmesh.ops.triangulate(bm, faces=bm.faces[:])
bm.to_mesh(me); bm.free()
for p in me.polygons:
    p.use_smooth = True
uvn = me.uv_layers.active.name
me.calc_tangents(uvmap=uvn)
uvl = me.uv_layers.active.data
cn = me.corner_normals

def g(x, y, z):  # Blender (z lên, -y trước) -> glTF (y lên, +z trước)
    return (x, z, -y)

dinh = {}  # (vidx, u, v) -> chỉ số mới
ds = []
tam = []
for p in me.polygons:
    t = []
    for li in p.loop_indices:
        l = me.loops[li]
        u, v = uvl[li].uv
        k = (l.vertex_index, round(u, 5), round(v, 5))
        if k not in dinh:
            dinh[k] = len(ds)
            co = me.vertices[l.vertex_index].co
            n = cn[li].vector
            ds.append((g(*co), g(*n), (u, 1.0 - v), g(*l.tangent), l.bitangent_sign))
        t.append(dinh[k])
    tam.append(t)

f = lambda a: ' '.join('%.5f' % x for x in a)
with open(out, 'w') as fo:
    fo.write('# Suzanne Blender %s: v px py pz nx ny nz u v tx ty tz w (truc glTF, v glTF di xuong)\n' % bpy.app.version_string)
    for p_, n_, uv_, t_, s_ in ds:
        fo.write('v %s %s %s %s %d\n' % (f(p_), f(n_), f(uv_), f(t_), int(round(s_))))
    for t in tam:
        fo.write('f %d %d %d\n' % tuple(t))
print('XONG', len(ds), len(tam))
