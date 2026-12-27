extends Node
# Building kit of the mockups: a few shapes, made on the spot, with real sizes, so that courses of stone and slates have one scale.
const YS := 1.2
var k            # KnellLooks
var root: Node3D
var look := 1
var day := false
var segs: Array[Vector4] = []
var segw: Array[float] = []
var discs: Array[Vector3] = []
var flames := []
var rng := RandomNumberGenerator.new()
var ground_mats: Array[ShaderMaterial] = []
var shadows := 0

func col(h: String) -> Vector3:
	var c := Color(h); return Vector3(c.r, c.g, c.b)
func mat(kind: int, a: String, b := "", c := "", d := "", extra := {}) -> ShaderMaterial:
	var m := ShaderMaterial.new(); m.shader = load("res://shaders/look/world.gdshader")
	if b == "": b = a
	if c == "": c = a
	if d == "": d = c
	for p in [["kind", kind], ["look", look], ["ca", col(a)], ["cb", col(b)], ["cc", col(c)], ["cd", col(d)], ["day", 1.0 if day else 0.0]]: m.set_shader_parameter(p[0], p[1])
	for e in extra: m.set_shader_parameter(e, extra[e])
	if kind == 0: ground_mats.append(m)
	return m
func path(points: Array, w: float):
	for i in points.size() - 1: segs.append(Vector4(points[i].x, points[i].y, points[i + 1].x, points[i + 1].y)); segw.append(w)
func hand_paths():
	for m in ground_mats:
		m.set_shader_parameter("seg", segs); m.set_shader_parameter("segw", segw); m.set_shader_parameter("segs", segs.size()); m.set_shader_parameter("disc", discs); m.set_shader_parameter("discs", discs.size())
func on_path(p: Vector2) -> float:
	var d := 1e3
	for i in segs.size():
		var a := Vector2(segs[i].x, segs[i].y); var b := Vector2(segs[i].z, segs[i].w); d = min(d, p.distance_to(Geometry2D.get_closest_point_to_segment(p, a, b)) - segw[i])
	for q in discs: d = min(d, p.distance_to(Vector2(q.x, q.y)) - q.z)
	return d
func put(mesh: Mesh, m: Material, t := Transform3D.IDENTITY, shade := true) -> MeshInstance3D:
	var n := MeshInstance3D.new(); n.mesh = mesh; n.material_override = m; n.transform = t; n.extra_cull_margin = 8.0
	if not shade: n.cast_shadow = GeometryInstance3D.SHADOW_CASTING_SETTING_OFF
	root.add_child(n); return n
func at(p: Vector3, yaw := 0.0) -> Transform3D: return Transform3D(Basis(Vector3.UP, yaw), p)

# a flat outline pulled along z by d (both ends closed)
func pulled(poly: PackedVector2Array, d: float) -> ArrayMesh:
	var st := SurfaceTool.new(); st.begin(Mesh.PRIMITIVE_TRIANGLES)
	if Geometry2D.is_polygon_clockwise(poly): poly = poly.duplicate(); poly.reverse()
	var t := Geometry2D.triangulate_polygon(poly)
	for s in [1.0, -1.0]:
		st.set_normal(Vector3(0, 0, s))
		for i in range(0, t.size(), 3):
			for j in ([0, 1, 2] if s < 0 else [0, 2, 1]): st.add_vertex(Vector3(poly[t[i + j]].x, poly[t[i + j]].y, s * d * 0.5))
	for i in poly.size():
		var a := poly[i]; var b := poly[(i + 1) % poly.size()]; var n := Vector2(b.y - a.y, a.x - b.x).normalized()
		st.set_normal(Vector3(n.x, n.y, 0)); var v := [Vector3(a.x, a.y, d * 0.5), Vector3(b.x, b.y, d * 0.5), Vector3(b.x, b.y, -d * 0.5), Vector3(a.x, a.y, -d * 0.5)]
		for j in [0, 2, 1, 0, 3, 2]: st.add_vertex(v[j])
	return st.commit()
# ground of a level: outline in x z, from y0 up to y1
func level(poly: Array, y0: float, y1: float, top: Material, side: Material, cope: Material = null, bank := 0.0):
	var p := PackedVector2Array(poly)
	if Geometry2D.is_polygon_clockwise(p): p.reverse()
	var st := SurfaceTool.new(); st.begin(Mesh.PRIMITIVE_TRIANGLES); st.set_normal(Vector3.UP); var t := Geometry2D.triangulate_polygon(p)
	for i in range(0, t.size(), 3):
		for j in [0, 1, 2]: st.add_vertex(Vector3(p[t[i + j]].x, y1, p[t[i + j]].y))
	put(st.commit(), top)
	var out := p
	if bank > 0.0:
		var o := Geometry2D.offset_polygon(p, bank, Geometry2D.JOIN_MITER)
		if o.size() > 0 and o[0].size() == p.size():
			out = o[0]
			var best := 0
			for i in out.size():
				if out[i].distance_to(p[0]) < out[best].distance_to(p[0]): best = i
			var r := PackedVector2Array()
			for i in out.size(): r.append(out[(i + best) % out.size()])
			out = r
	for i in p.size():
		var a := p[i]; var b := p[(i + 1) % p.size()]; var a2 := out[i]; var b2 := out[(i + 1) % p.size()]; var l := a.distance_to(b); var mid := (a + b) * 0.5; var yaw := atan2(-(b - a).y, (b - a).x)
		if bank > 0.0:
			st = SurfaceTool.new(); st.begin(Mesh.PRIMITIVE_TRIANGLES); var v := [Vector3(a.x, y1, a.y), Vector3(b.x, y1, b.y), Vector3(b2.x, y0, b2.y), Vector3(a2.x, y0, a2.y)]; var n: Vector3 = (v[3] - v[0]).cross(v[1] - v[0]).normalized()
			if n.y < 0: n = -n
			st.set_normal(n)
			for j in [0, 1, 2, 0, 2, 3]: st.add_vertex(v[j])
			put(st.commit(), side)
		else:
			put(pulled(PackedVector2Array([Vector2(-l / 2, y0), Vector2(l / 2, y0), Vector2(l / 2, y1 - 0.02), Vector2(-l / 2, y1 - 0.02)]), 0.3), side, at(Vector3(mid.x, 0, mid.y), yaw))
			if cope: box(Vector3(mid.x, y1 - 0.06, mid.y), Vector3(l + 0.2, 0.2, 0.5), yaw, cope)
func box(p: Vector3, s: Vector3, yaw: float, m: Material) -> MeshInstance3D:
	return put(pulled(PackedVector2Array([Vector2(-s.x / 2, 0), Vector2(s.x / 2, 0), Vector2(s.x / 2, s.y), Vector2(-s.x / 2, s.y)]), s.z), m, at(p, yaw))
func beam(a: Vector3, b: Vector3, w: float, m: Material):
	var d := b - a; var t := Transform3D(Basis.looking_at(d.normalized(), Vector3.UP if absf(d.normalized().y) < 0.95 else Vector3.RIGHT), (a + b) / 2); put(pulled(PackedVector2Array([Vector2(-w / 2, -w / 2), Vector2(w / 2, -w / 2), Vector2(w / 2, w / 2), Vector2(-w / 2, w / 2)]), d.length()), m, t)
func roof(p: Vector3, w: float, d: float, h: float, yaw: float, m: Material, wall: Material = null, over := 0.35):
	# ridge along x
	for s in [1.0, -1.0]:
		var sl := Vector2(d / 2 + over, h * (1.0 + over / (d / 2))).length(); var ang := atan2(h, d / 2)
		var t := at(p, yaw) * Transform3D(Basis(Vector3.RIGHT, 0), Vector3(0, h, 0)) * Transform3D(Basis(Vector3.UP, 0 if s > 0 else PI) * Basis(Vector3.RIGHT, -(PI / 2 - ang)), Vector3.ZERO)
		put(pulled(PackedVector2Array([Vector2(-w / 2 - over, -sl), Vector2(w / 2 + over, -sl), Vector2(w / 2 + over, 0.06), Vector2(-w / 2 - over, 0.06)]), 0.16), m, t)
	if wall: put(pulled(PackedVector2Array([Vector2(-d / 2, 0), Vector2(d / 2, 0), Vector2(0, h)]), w), wall, at(p, yaw + PI / 2))
func spire(p: Vector3, w: float, h: float, yaw: float, m: Material):
	for i in 4:
		var ang := atan2(h, w / 2); var sl := Vector2(w / 2, h).length(); var t := at(p + Vector3(0, h, 0), yaw + i * PI / 2) * Transform3D(Basis(Vector3.RIGHT, -(PI / 2 - ang)), Vector3.ZERO)
		put(pulled(PackedVector2Array([Vector2(-w / 2, -sl), Vector2(w / 2, -sl), Vector2(0, 0)]), 0.12), m, t)
func arch_wall(p: Vector3, w: float, h: float, thick: float, yaw: float, open: Array, m: Material, crenel := false):
	# open: [middle x, half width, height of the crown, foot] ...
	var o := PackedVector2Array([Vector2(-w / 2, 0)])
	for a in open:
		var r: float = a[1]; var up: float = a[2] - r * 1.25
		o.append(Vector2(a[0] - r, 0)); o.append(Vector2(a[0] - r, up))
		for i in range(1, 10): var u := i / 10.0; var x := -r + 2 * r * u; o.append(Vector2(a[0] + x, up + 1.25 * r * pow(1.0 - pow(absf(x / r), 1.6), 0.62)))
		o.append(Vector2(a[0] + r, up)); o.append(Vector2(a[0] + r, 0))
	o.append(Vector2(w / 2, 0)); o.append(Vector2(w / 2, h))
	if crenel:
		var n := int(w / 1.3); var s := w / (n * 2 + 1)
		for i in n: var x := w / 2 - s * (i * 2 + 1); o.append(Vector2(x, h)); o.append(Vector2(x, h - 0.6)); o.append(Vector2(x - s, h - 0.6)); o.append(Vector2(x - s, h))
	o.append(Vector2(-w / 2, h)); put(pulled(o, thick), m, at(p, yaw))
func stairs(p: Vector3, yaw: float, w: float, n: int, rise: float, run: float, m: Material, cheek: Material = null):
	# climbs towards -z (turned by yaw), foot at p
	var b := Basis(Vector3.UP, yaw)
	for i in n: box(p + b * Vector3(0, -0.3, -run * (i + 0.5)), Vector3(w, 0.3 + rise * (i + 1), run + 0.02), yaw, m)
	if cheek:
		for s in [-1.0, 1.0]:
			var q := PackedVector2Array([Vector2(0.35, -0.3), Vector2(0.35, 0.55), Vector2(0, 0.55), Vector2(-run * n, rise * n + 0.55), Vector2(-run * n - 0.3, rise * n + 0.55), Vector2(-run * n - 0.3, -0.3)])
			put(pulled(q, 0.36), cheek, at(p + b * Vector3(s * (w / 2 + 0.18), 0, 0), yaw - PI / 2))
func thing(name: String, p: Vector3, yaw := 0.0, s := 1.0, tint := Color(1, 1, 1, 1)) -> MeshInstance3D:
	var n: MeshInstance3D = k.thing(name); n.transform = Transform3D(Basis(Vector3.UP, yaw).scaled(Vector3.ONE * s), p); n.set_instance_shader_parameter("tint", tint); root.add_child(n); return n
func omni(p: Vector3, c: Color, e: float, r: float, shade := false, fogged := 1.0) -> OmniLight3D:
	var l := OmniLight3D.new(); l.position = Vector3(p.x, p.y * YS, p.z); l.light_color = c; l.light_energy = e; l.omni_range = r; l.omni_attenuation = 1.1; l.shadow_enabled = shade; l.shadow_bias = 0.06; l.shadow_blur = 1.0 if look == 2 else 0.2; l.light_volumetric_fog_energy = fogged; l.light_specular = 1.0; root.add_child(l); return l
func fire(p: Vector3, h: float, w := 0.0): flames.append([p, h, w if w > 0 else h * 0.55])
func box_blob(r: float) -> SphereMesh:
	var s := SphereMesh.new(); s.radius = r; s.height = r * 2; s.radial_segments = 14; s.rings = 7; return s
func multi(mesh: Mesh, m: Material, all: Array):   # [transform, colour, normal]
	var mm := MultiMesh.new(); mm.transform_format = MultiMesh.TRANSFORM_3D; mm.use_colors = true; mm.use_custom_data = true; mm.mesh = mesh; mm.instance_count = all.size()
	for i in all.size(): mm.set_instance_transform(i, all[i][0]); mm.set_instance_color(i, all[i][1]); var n: Vector3 = all[i][2]; mm.set_instance_custom_data(i, Color(n.x, n.y, n.z))
	var mi := MultiMeshInstance3D.new(); mi.multimesh = mm; mi.material_override = m; mi.extra_cull_margin = 5.0; root.add_child(mi)
var leaves := []
var blades := []
func linear(c: Color) -> Color: return c.srgb_to_linear()
func crown(p: Vector3, r: Vector3, cols: Array, n: int, size: float):
	for i in n:
		var d := Vector3(rng.randfn(), rng.randfn(), rng.randfn()).normalized(); if d.y < -0.35: d.y = -d.y * 0.5
		var q := p + d * r * rng.randf_range(0.72, 1.05); var lit := clampf(0.5 + d.y * 0.4 - d.x * 0.25 + rng.randf_range(-0.22, 0.22), 0, 0.999); var c: Color = cols[int(lit * cols.size())]
		leaves.append([Transform3D(Basis().scaled(Vector3.ONE * size * rng.randf_range(0.7, 1.25)), q), linear(c), (d + Vector3(0, 0.25, 0)).normalized()])
func trunk(p: Vector3, h: float, r: float, m: Material):
	var c := CylinderMesh.new(); c.top_radius = r * 0.6; c.bottom_radius = r * 1.25; c.height = h; c.radial_segments = 7; c.rings = 1; put(c, m, at(p + Vector3(0, h / 2, 0), rng.randf() * 3))
func leafy(p: Vector3, h: float, r: float, cols: Array, bark: Material, n := 260, size := 0.75):
	trunk(p, h * 0.6, r * 0.10 + 0.06, bark)
	for i in 5: var a := i * 1.257 + rng.randf(); var o := Vector3(cos(a), 0, sin(a)) * r * 0.48; crown(p + Vector3(o.x, h * rng.randf_range(0.62, 0.78), o.z), Vector3(r, r * 0.72, r) * 0.62, cols, n / 7, size)
	crown(p + Vector3(0, h * 0.9, 0), Vector3(r, r * 0.8, r) * 0.7, cols, n * 2 / 7, size)
func inked(p: Vector3, h: float, r: float, m: Material, bark: Material):      # a tree as a wood carver sees it: three round clouds
	trunk(p, h * 0.65, 0.10 + r * 0.08, bark)
	for q in [[0, 0.95, 0.0, 0.62], [-0.55, 0.70, 0.1, 0.60], [0.55, 0.68, 0.15, 0.58], [0.05, 0.60, 0.45, 0.52]]: put(box_blob(r * q[3]), m, Transform3D(Basis(), p + Vector3(q[0] * r, q[1] * h, q[2] * r)))
func bush(p: Vector3, r: float, cols: Array, n := 60, size := 0.42): crown(p + Vector3(0, r * 0.35, 0), Vector3(r, r * 0.75, r), cols, n, size)
func grass(c: Vector3, r: Vector2, n: int, h: float, cols: Array, off := 0.25):
	for i in n:
		var g := Vector2(rng.randf_range(-1, 1), rng.randf_range(-1, 1)); if g.length() > 1.0: continue
		var q := Vector2(c.x, c.z) + g * r; if on_path(q) < off: continue
		blades.append([Transform3D(Basis(Vector3.UP, rng.randf() * 6.3).scaled(Vector3(1, rng.randf_range(0.6, 1.3), 1) * h), Vector3(q.x, c.y, q.y)), linear(cols[rng.randi() % cols.size()]), Vector3.UP])
func finish():
	hand_paths()
	if leaves.size() > 0:
		var q := QuadMesh.new(); var m := ShaderMaterial.new(); m.shader = load("res://shaders/look/leaf.gdshader"); m.set_shader_parameter("look", look); multi(q, m, leaves)
	if blades.size() > 0:
		var st := SurfaceTool.new(); st.begin(Mesh.PRIMITIVE_TRIANGLES); st.set_normal(Vector3.UP)
		for i in 6:
			var a := i * 1.05; var d := Vector3(cos(a), 0, sin(a)); var s := Vector3(-d.z, 0, d.x) * 0.06; var tip := d * (0.18 + 0.10 * (i % 3)) + Vector3(0, 0.75 + 0.12 * (i % 2), 0)
			st.set_uv(Vector2(0, 0)); st.add_vertex(d * 0.05 - s); st.add_vertex(d * 0.05 + s); st.set_uv(Vector2(0, 1)); st.add_vertex(tip)
		var m := ShaderMaterial.new(); m.shader = load("res://shaders/look/leaf.gdshader"); m.set_shader_parameter("blade", 1.0); m.set_shader_parameter("look", look); multi(st.commit(), m, blades)
	print("looks: leaves ", leaves.size(), " blades ", blades.size())
