extends "res://looks/kit.gd"
# Three directions for the look of the world, each as a night place of act 1, a day place of act 2 and that night place from above.
var arg := {}
var shot := "night"
var env := Environment.new()
var post: ShaderMaterial
var actors := []
var warden := 0
var cam: Camera3D
var P := {}          # palette of the scene: materials by name

func _ready():
	var a := OS.get_cmdline_user_args(); look = {"a": 1, "b": 2, "c": 3}[a[0]]; shot = a[1]; rng.seed = 7; day = shot == "day"
	for i in range(3, a.size()): var q := a[i].split("="); arg[q[0]] = q[1]
	k = ClassDB.instantiate("KnellLooks"); add_child(k); var s: Vector2i = [Vector2i(640, 360), Vector2i(960, 540), Vector2i(960, 540)][look - 1]
	if shot == "layout": s = Vector2i(960, 540)
	k.open(look, day, s.x, s.y); root = k.stage(); cam = k.cam(); cam.far = 400.0; cam.near = 0.3
	post = ShaderMaterial.new(); post.shader = load("res://shaders/look/post.gdshader"); post.render_priority = 100; post.set_shader_parameter("look", look); post.set_shader_parameter("day", 1.0 if day else 0.0)
	var q := QuadMesh.new(); var qm := MeshInstance3D.new(); qm.mesh = q; qm.material_override = post; qm.extra_cull_margin = 16000; qm.position = Vector3(0, 0, -5); cam.add_child(qm)
	var we := WorldEnvironment.new(); we.environment = env; root.add_child(we); env.background_mode = Environment.BG_COLOR; env.background_color = Color.BLACK; env.ambient_light_source = Environment.AMBIENT_SOURCE_COLOR; env.tonemap_mode = Environment.TONE_MAPPER_LINEAR
	P = {}; call(["a", "b", "c"][look - 1] + ("_day" if day else "_night")); finish()
	if shot == "layout": plan()
	play()
	var out: String = a[2]
	for i in 3: await get_tree().process_frame
	await RenderingServer.frame_post_draw
	get_viewport().get_texture().get_image().save_png(out); print("looks: ", out); get_tree().quit()

func sun(dir: Vector3, c: Color, e: float, blur := 0.3, reach := 90.0):
	var l := DirectionalLight3D.new(); root.add_child(l); l.look_at_from_position(dir * 10, Vector3.ZERO); l.light_color = c; l.light_energy = e; l.shadow_enabled = true; l.shadow_blur = blur; l.directional_shadow_mode = DirectionalLight3D.SHADOW_PARALLEL_4_SPLITS; l.directional_shadow_max_distance = reach; l.shadow_bias = 0.04; l.shadow_normal_bias = 1.0; l.light_specular = 0.5; l.light_volumetric_fog_energy = 0.6
func air(from: float, over: float, gain := 1.0): post.set_shader_parameter("lay0", from); post.set_shader_parameter("layers", over); post.set_shader_parameter("gain", gain)
func ambient(c: Color, e: float): env.ambient_light_color = c; env.ambient_light_energy = e
func sky(top: String, low: String, moon := Vector4.ZERO, mc := "ffffff", horizon := 0.3):
	for p in [["sky_top", col(top)], ["sky_low", col(low)], ["moon", moon], ["moon_col", col(mc)], ["horizon", horizon]]: post.set_shader_parameter(p[0], p[1])
func mist(d: float, c: Color, e := 0.0, reach := 70.0): env.volumetric_fog_enabled = true; env.volumetric_fog_density = d; env.volumetric_fog_albedo = c; env.volumetric_fog_emission = c; env.volumetric_fog_emission_energy = e; env.volumetric_fog_length = reach; env.volumetric_fog_ambient_inject = 0.3; env.volumetric_fog_temporal_reprojection_enabled = false; env.volumetric_fog_anisotropy = 0.3
func low_mist(p: Vector3, s: Vector3, d: float, c: Color):
	var f := FogVolume.new(); f.size = s; f.position = p; var m := FogMaterial.new(); m.density = d; m.albedo = c; m.edge_fade = 0.45; f.material = m; root.add_child(f)
func bloom(e: float, t := 0.75): env.glow_enabled = true; env.glow_intensity = e; env.glow_hdr_threshold = t; env.glow_bloom = 0.04; env.glow_blend_mode = Environment.GLOW_BLEND_MODE_SCREEN
func see(target: Vector3, pitch: float, fov: float, wide: float, shift := 0.0):
	var t := Vector3(target.x, target.y * YS, target.z); var h := wide * 9.0 / 16.0; var dist := h / 2 / tan(deg_to_rad(fov / 2)); var b := Basis(Vector3.RIGHT, -deg_to_rad(pitch))
	cam.set_frustum(2 * tan(deg_to_rad(fov / 2)) * cam.near, Vector2(0, shift * 2 * tan(deg_to_rad(fov / 2)) * cam.near), cam.near, cam.far); cam.keep_aspect = Camera3D.KEEP_HEIGHT; cam.global_transform = Transform3D(b, t + b.z * dist)

func lamp(p: Vector3, e := 3.0, r := 7.0, yaw := 0.0, shade := true, c := Color(1.0, 0.62, 0.28)):
	if look == 1: e *= 2.3; r *= 1.15
	if look == 3: c = Color(1.0, 0.90, 0.10); shade = false
	box(p + Vector3(0.62 * cos(yaw), 1.42, -0.62 * sin(yaw)), Vector3(0.17, 0.30, 0.17), yaw, mat(4, "ffc870", "", "", "", {"glow": 3.0 if look != 3 else 1.0})).cast_shadow = GeometryInstance3D.SHADOW_CASTING_SETTING_OFF
	thing("lamp_post", p, yaw).cast_shadow = GeometryInstance3D.SHADOW_CASTING_SETTING_OFF; fire(p + Vector3(0.62 * cos(yaw), 1.55, -0.62 * sin(yaw)), 0.34, 0.2); omni(p + Vector3(0.62 * cos(yaw), 1.75, -0.62 * sin(yaw)), c, e, r, shade)
func candles(p: Vector3, e := 2.0, r := 5.0, n := 7):
	for i in n: var q := p + Vector3(rng.randf_range(-0.7, 0.7), 0, rng.randf_range(-0.2, 0.4)); thing(["candle0", "candle1", "candle2"][i % 3], q, rng.randf() * 6); fire(q + Vector3(0, 0.22, 0), 0.16)
	omni(p + Vector3(0, 0.9, 0.7), Color(1.0, 0.58, 0.25) if look != 3 else Color(1.0, 0.90, 0.10), e, r, false)
func tower(p: Vector3, w: float, h: float, stone: Material, slate: Material, cope: Material, lit := 6.0, storeys := 3):
	box(p, Vector3(w, h, w), 0, stone); box(p, Vector3(w + 0.8, h * 0.12, w + 0.8), 0, stone)
	for sx in [-1, 1]:
		for sz in [-1, 1]: box(p + Vector3(sx * w * 0.5, 0, sz * w * 0.5), Vector3(0.7, h * 0.86, 0.7), 0, stone)
	for i in storeys: box(p + Vector3(0, h * (i + 1) / storeys - 0.15, 0), Vector3(w + 0.5, 0.3, w + 0.5), 0, cope)
	var q := p + Vector3(0, h, 0)      # the bell chamber: four open sides
	for i in 4: var b := Basis(Vector3.UP, i * PI / 2); arch_wall(q + b * Vector3(0, 0, w / 2 - 0.2), w, 3.2, 0.4, i * PI / 2, [[0.0, w * 0.27, 2.5]], stone)
	thing("bell", q + Vector3(0, 2.0, 0), 0.0, 5.0); box(q + Vector3(0, 3.1, 0), Vector3(w + 0.6, 0.3, w + 0.6), 0, cope); spire(q + Vector3(0, 3.4, 0), w + 0.5, w * 1.5, 0, slate)
	if lit > 0:
		box(q + Vector3(0, 0.2, 0), Vector3(w * 0.5, 2.2, w * 0.5), 0, mat(4, "ffb050", "", "", "", {"glow": 3.0}))
		omni(q + Vector3(0, 0.9, 0), Color(1.0, 0.66, 0.30), lit, w * 2.6)
	for i in 2: box(p + Vector3(0, h * (0.42 + 0.26 * i), w / 2 + 0.01), Vector3(0.5, 1.2, 0.1), 0, P.win if i == 1 else P.dark)
func house(p: Vector3, w: float, d: float, h: float, yaw: float, wall: Material, wood: Material, slate: Material, o := {}):
	var b := Basis(Vector3.UP, yaw); var ground_h: float = o.get("foot", h * 0.45); box(p, Vector3(w, ground_h, d), yaw, o.get("base", P.stone)); box(p + Vector3(0, ground_h, 0), Vector3(w + 0.3, h - ground_h, d + 0.3), yaw, wall)
	roof(p + Vector3(0, h, 0), w + 0.3, d + 0.3, o.get("roof", d * 0.62), yaw, slate, wall)
	for y in [ground_h, h - 0.2]: box(p + Vector3(0, y, 0), Vector3(w + 0.42, 0.2, d + 0.42), yaw, wood)
	var n := int(maxf(2, round(w / 1.5)))
	for i in n + 1:
		for s in [-1, 1]: box(p + b * Vector3(-w / 2 - 0.08 + (w + 0.16) * i / n, ground_h, s * (d / 2 + 0.16)), Vector3(0.18, h - ground_h, 0.12), yaw, wood)
	var nd := int(maxf(2, round(d / 1.6)))
	for i in nd + 1:
		for s in [-1, 1]: box(p + b * Vector3(s * (w / 2 + 0.16), ground_h, -d / 2 - 0.08 + (d + 0.16) * i / nd), Vector3(0.12, h - ground_h, 0.18), yaw, wood)
	for i in n:      # windows above, a door and windows below
		if i % 2 == int(o.get("odd", 0)) or o.get("all", false): box(p + b * Vector3(-w / 2 + w * (i + 0.5) / n, ground_h + (h - ground_h) * 0.28, d / 2 + 0.17), Vector3(0.75, (h - ground_h) * 0.5, 0.06), yaw, P.dark if look == 2 and not day and i == int(o.get("dark", 2)) else P.win)
	for i in nd: box(p + b * Vector3(float(o.get("side", 1)) * (w / 2 + 0.17), ground_h + (h - ground_h) * 0.28, -d / 2 + d * (i + 0.5) / nd), Vector3(0.06, (h - ground_h) * 0.5, 0.7), yaw, P.win if i % 2 == 0 else P.dark)
	var dx: float = o.get("door", -w / 4); box(p + b * Vector3(dx, 0, d / 2 + 0.03), Vector3(1.0, minf(1.9, ground_h - 0.1), 0.1), yaw, P.dark); box(p + b * Vector3(dx + 1.6, 0.8, d / 2 + 0.03), Vector3(0.7, 0.8, 0.08), yaw, P.win)
	if o.get("chimney", true): box(p + b * Vector3(w * 0.32, h * 0.5, -d * 0.18), Vector3(0.7, h * 0.5 + d * 0.62 + 0.7, 0.7), yaw, P.stone)
func far_hill(p: Vector3, r: Vector3, m: Material): var s := SphereMesh.new(); s.radius = 1; s.height = 2; s.radial_segments = 40; s.rings = 20; put(s, m, Transform3D(Basis().scaled(r), p), false)
func graves(c: Vector3, r: Vector2, n: int):
	for i in n: var q := c + Vector3(rng.randf_range(-r.x, r.x), 0, rng.randf_range(-r.y, r.y)); thing(["grave0", "grave_cross", "grave1", "grave2", "grave_broken"][i % 5], q, rng.randf_range(-0.3, 0.3))
func rail(a: Vector3, b: Vector3, m: Material):
	var n := int(a.distance_to(b) / 1.5) + 1
	for i in n + 1: box(a.lerp(b, float(i) / n), Vector3(0.16, 1.0, 0.16), 0, m)
	beam(a + Vector3(0, 0.92, 0), b + Vector3(0, 0.92, 0), 0.12, m); beam(a + Vector3(0, 0.5, 0), b + Vector3(0, 0.5, 0), 0.09, m)

# ---------------------------------------------------------------- A: lantern-lit depths
func a_night():
	sun(Vector3(-0.55, 0.75, -0.42), Color(0.42, 0.62, 1.0), 1.7, 0.2); ambient(Color(0.26, 0.38, 0.78), 0.26); bloom(0.7, 0.7); mist(0.020, Color(0.34, 0.46, 0.70), 0.05)
	env.ssr_enabled = true; env.ssr_max_steps = 96; env.ssr_depth_tolerance = 0.5; sky("0b1020", "27395a", Vector4.ZERO, "9fb8e0", 0.35)
	P = {stone = mat(1, "56617a", "3d4760", "33483f", "", {"wet": 1.0}), cope = mat(1, "77839a", "5d6880", "3f5748"), land = mat(0, "6d7485", "4d5568", "26352f", "1c2826", {"wet": 1.0}), slate = mat(2, "33405c", "27324a"), wood = mat(3, "4a3a34", "33282a"), dark = mat(3, "07080e"), win = mat(4, "ffb255", "", "", "", {"glow": 2.6}), water = mat(5, "101a2c", "1a2a44"), wall = mat(3, "6a6260", "544e52"), black = mat(3, "05070c")}
	path([Vector2(-7, 1), Vector2(-1.5, -0.5), Vector2(8, 0.2)], 2.6); path([Vector2(-1.6, -7), Vector2(-1.6, 0)], 1.3); path([Vector2(-2, -13), Vector2(-2, -6)], 1.8); path([Vector2(16, 0.2), Vector2(26, 0.2), Vector2(27, -12)], 1.9); path([Vector2(-7, 1), Vector2(-15, 4), Vector2(-17, 12)], 1.7); path([Vector2(-12, -9), Vector2(8, -9)], 1.2); path([Vector2(-14, -0.6), Vector2(-20, -3), Vector2(-27, 0)], 1.4); path([Vector2(25, 3), Vector2(25, 12), Vector2(31, 14)], 1.5); path([Vector2(-17, 10), Vector2(0, 14), Vector2(10, 13)], 1.6)
	discs = [Vector3(0, 0, 3.6), Vector3(27, -14, 4.0), Vector3(9, 13, 3.2)]
	# the ledge of the fight, the wall behind it, the court of the gatehouse above
	level([Vector2(-10, -4.6), Vector2(7.2, -4.6), Vector2(8.2, -2.4), Vector2(7.8, 2.6), Vector2(4.0, 5.0), Vector2(-4, 5.4), Vector2(-7, 7.4), Vector2(-12.5, 6.5), Vector2(-12.5, -1.0)], -7, 0, P.land, P.stone, P.cope)
	level([Vector2(-15, -14), Vector2(3.6, -14), Vector2(3.6, -9), Vector2(6.0, -7), Vector2(6.0, -4.5), Vector2(0.0, -4.5), Vector2(0.0, -5.2), Vector2(-3.2, -5.2), Vector2(-3.2, -4.5), Vector2(-15, -4.5)], -7, 3.2, P.land, P.stone, P.cope)
	omni(Vector3(-3.6, 5.2, -4.2), Color(1, 0.62, 0.3), 5.0, 6.5); stairs(Vector3(-1.6, 0, -0.9), 0, 2.4, 11, 0.291, 0.40, P.cope, P.stone)
	thing("gatehouse_front", Vector3(-2, 3.2, -10.2)); box(Vector3(-2, 3.2, -14.0), Vector3(9.4, 7.4, 5.6), 0, P.stone); spire(Vector3(-6.2, 10.6, -12), 3.6, 4.0, 0, P.slate); spire(Vector3(2.2, 10.6, -12), 3.6, 4.0, 0, P.slate); omni(Vector3(-2, 4.8, -8.8), Color(1, 0.6, 0.27), 12.0, 10, true); lamp(Vector3(-5.0, 3.2, -7.2), 3.0, 7.0, PI, false)
	arch_wall(Vector3(-11.5, 3.2, -8.5), 6.0, 3.4, 0.6, 0.0, [[0.0, 0.9, 2.4]], P.stone, true)
	house(Vector3(-11.5, 3.2, -12.0), 6, 4, 4.4, 0, P.wall, P.wood, P.slate)
	# bridge over the drop, and the next light
	for i in 2: arch_wall(Vector3(12.2, -7, 0.2 + (1.45 if i == 0 else -1.45)), 9.6, 7.75, 0.35, 0, [[-2.3, 1.7, 6.3], [2.3, 1.7, 6.3]], P.stone)
	box(Vector3(12.2, -0.6, 0.2), Vector3(9.6, 0.6, 2.8), 0, P.cope)
	level([Vector2(16.6, -4), Vector2(23, -5.5), Vector2(23, -18), Vector2(32, -18), Vector2(32, 5), Vector2(17, 4)], -7, 0, P.land, P.stone, P.cope)
	# the valley and the tower that is seen from everywhere
	level([Vector2(-60, 60), Vector2(80, 60), Vector2(80, -90), Vector2(-60, -90)], -7.6, -7, P.water, P.stone)
	level([Vector2(9.5, -14), Vector2(21, -15), Vector2(21, -28), Vector2(8.5, -27)], -7.5, -5.4, P.land, P.stone, P.cope); tower(Vector3(11.6, -7.4, -19.0), 4.4, 7.0, P.stone, P.slate, P.cope, 16.0)
	stairs(Vector3(23.4, -5.4, -15.8), PI / 2 * 3, 2.2, 18, 0.30, 0.13, P.cope); lamp(Vector3(17.8, -5.4, -16.0), 3.5, 8.0)
	low_mist(Vector3(12, -6.5 * YS, -8), Vector3(110, 8, 110), 0.16, Color(0.40, 0.56, 0.86)); lamp(Vector3(12.2, 0, -1.0), 3.0, 7.0, 0.0, false)
	# to the left a garden terrace, to the right below a landing: seen only from above
	level([Vector2(-31, -13), Vector2(-15.2, -13), Vector2(-15.2, 3.0), Vector2(-24, 5.0), Vector2(-31, 2)], -7, 1.6, P.land, P.stone, P.cope); house(Vector3(-24, 1.6, -9), 6, 4.4, 4.4, 0.2, P.wall, P.wood, P.slate); lamp(Vector3(-20, 1.6, -4.6), 4.0, 8.0); lamp(Vector3(-27, 1.6, 0), 3.0, 7.0); graves(Vector3(-27, 1.6, -3), Vector2(2, 2), 8); thing("tree_b", Vector3(-17.4, 1.6, -9.6), 1.0, 2.0, Color(0.10, 0.11, 0.16, 0.4)); stairs(Vector3(-11.4, 0, -0.6), PI / 2, 2.2, 6, 0.27, 0.62, P.cope)
	level([Vector2(19, 8), Vector2(35, 8), Vector2(35, 18), Vector2(19, 18)], -7, -4.4, P.land, P.stone, P.cope); stairs(Vector3(25, -4.4, 10.0), 0, 2.4, 14, 0.314, 0.36, P.cope, P.stone); lamp(Vector3(22, -4.4, 11), 4.0, 8.0); lamp(Vector3(30, -4.4, 13), 4.0, 8.0); arch_wall(Vector3(30, -4.4, 10), 5, 3.6, 0.7, 0, [[0.0, 1.1, 2.8]], P.stone, true)
	for q in [Vector2(-34, -20), Vector2(-14, -22), Vector2(0, -24), Vector2(37, -2), Vector2(16.6, 12), Vector2(-26, 9), Vector2(38, -14), Vector2(24, -26)]: put(box_blob(2.6), P.stone, Transform3D(Basis().scaled(Vector3(1.4, 0.7, 1.0)), Vector3(q.x, -7, q.y)))
	# lower quay in front, on the way round
	level([Vector2(-22, 8), Vector2(-14, 8), Vector2(-4, 10.5), Vector2(14, 9.5), Vector2(15, 17), Vector2(-22, 17)], -7, -4.4, P.land, P.stone, P.cope); stairs(Vector3(-13.4, -4.4, 11.6), 0.25, 2.4, 14, 0.314, 0.36, P.cope, P.stone); lamp(Vector3(9.4, -4.4, 11.4), 4.0, 8.0); lamp(Vector3(-17, -4.4, 11.0), 3.5, 8.0); house(Vector3(3, -4.4, 13.8), 6, 4, 4.2, 0, P.wall, P.wood, P.slate)
	thing("well", Vector3(9.8, -4.4, 14.0)); arch_wall(Vector3(27, 0, -17.5), 9, 6, 0.8, 0, [[0.0, 1.6, 4.2]], P.stone, true); lamp(Vector3(24.0, 0, -13.0), 4.0, 8.0); lamp(Vector3(25.5, 0, -1.6), 4.0, 8.0); graves(Vector3(29.5, 0, -8), Vector2(1.6, 5), 9)
	# lights and things of the ledge
	thing("wayside_shrine", Vector3(3.9, 0, -3.7), 0, 1.15); candles(Vector3(3.9, 0, -2.7), 4.2, 7.5, 9); lamp(Vector3(-5.4, 0, -1.6), 5.0, 8.5); lamp(Vector3(7.0, 0, -1.9), 3.6, 7.0, 0.0, false); lamp(Vector3(16.9, 0, -1.6), 4.0, 8.0)
	graves(Vector3(-8.6, 0, -2.9), Vector2(1.6, 1.0), 6); thing("statue_a", Vector3(1.0, 3.2, -5.4)); thing("statue_a", Vector3(-4.4, 3.2, -5.4)); thing("barrel", Vector3(6.4, 0, 2.9)); thing("barrel", Vector3(5.8, 0, 3.4)); thing("railing", Vector3(-9.6, 0, 6.2), 0.4)
	rail(Vector3(-3.4, 0, 5.1), Vector3(3.6, 0, 4.8), P.black)
	thing("tree_b", Vector3(-9.6, 0, -3.4), 0.6, 2.0, Color(0.10, 0.11, 0.16, 0.4)); thing("tree", Vector3(6.2, 3.2, -6.6), 2.0, 1.7, Color(0.10, 0.11, 0.16, 0.4))
	# in front of the eye, all black
	if shot != "layout": thing("tree", Vector3(-7.0, 0.2, 6.2), 0.4, 2.2, Color(0.01, 0.012, 0.02, 0.0))
	see(Vector3(1.8, 0.6, 0.0), 25, 38, 21.0, 0.15); post.set_shader_parameter("vig", 0.6); air(26, 60, 1.65)
	fight(Vector3(0.4, 0, 1.3))
func a_day():
	sun(Vector3(-0.66, 0.48, 0.60), Color(1.0, 0.74, 0.42), 4.2, 0.2); ambient(Color(0.38, 0.54, 1.0), 0.80); bloom(0.4, 0.8); mist(0.005, Color(0.62, 0.68, 0.84), 0.02)
	env.ssr_enabled = true; env.ssr_max_steps = 96; sky("4f6c9c", "c3c4d2", Vector4.ZERO, "ffd9a0", 0.3)
	P = {stone = mat(1, "7d7268", "5f564f", "5a6038", "", {"wet": 0.5}), cope = mat(1, "a09384", "85796c", "6d6f45"), land = mat(0, "8a7058", "6b5444", "5f5a30", "4a4a2c", {"wet": 0.9}), slate = mat(2, "7a4a34", "5d382c"), wood = mat(3, "4c342a", "382620"), dark = mat(3, "120d10"), win = mat(4, "ffb860", "", "", "", {"glow": 2.0}), water = mat(5, "39435a", "6c6f80"), wall = mat(3, "b39a78", "9a8064"), black = mat(3, "0d0a0c"), hill = mat(6, "4e6486", "5f7698")}
	path([Vector2(-14, 6), Vector2(-5, 2.2), Vector2(2, 0.6), Vector2(9, 0.2), Vector2(20, -1)], 2.2); path([Vector2(-1.2, -5), Vector2(-1.2, 1)], 1.2); path([Vector2(-8, -7), Vector2(10, -7)], 1.6)
	level([Vector2(-20, -4.4), Vector2(24, -4.4), Vector2(24, 4.0), Vector2(8, 4.4), Vector2(1, 6.0), Vector2(-7, 9.5), Vector2(-20, 14)], -8, 0, P.land, P.stone, P.cope)
	level([Vector2(-6.4, -16), Vector2(13, -16), Vector2(13, -4.2), Vector2(0.2, -4.2), Vector2(0.2, -5.0), Vector2(-2.6, -5.0), Vector2(-2.6, -4.2), Vector2(-6.4, -4.2)], -8, 2.6, P.land, P.stone, P.cope)
	stairs(Vector3(-1.2, 0, -1.4), 0, 2.2, 9, 0.29, 0.40, P.cope, P.stone)
	house(Vector3(5.4, 2.6, -9.6), 9.0, 5.0, 5.0, 0.0, P.wall, P.wood, P.slate, {"door": -3.6, "all": true}); thing("inn_sign", Vector3(-0.6, 2.6, -6.4)); omni(Vector3(1.6, 4.6, -6.0), Color(1, 0.62, 0.3), 2.5, 6)
	level([Vector2(-80, 40), Vector2(80, 40), Vector2(80, -120), Vector2(-80, -120)], -8.6, -8, P.water, P.stone); level([Vector2(-34, -16), Vector2(-9, -20), Vector2(-9, -34), Vector2(-34, -36)], -9, -6, P.land, P.stone, P.cope); tower(Vector3(-13.5, -6, -25), 4.6, 9.0, P.stone, P.slate, P.cope, 0)
	for q in [Vector3(-24, -9, -62), Vector3(10, -9, -80), Vector3(50, -9, -70)]: far_hill(q, Vector3(30, 13, 18), P.hill)
	low_mist(Vector3(-10, -8, -22), Vector3(110, 8, 90), 0.16, Color(0.86, 0.88, 1.0))
	var gold := [Color("4a2a20"), Color("7a3a20"), Color("b05a24"), Color("d98a30"), Color("f2b84a")]
	leafy(Vector3(-8.2, 0, -2.6), 5.2, 2.6, gold, P.wood, 420, 0.42); leafy(Vector3(11.4, 2.6, -6.2), 4.6, 2.0, gold, P.wood, 360, 0.42); leafy(Vector3(-5.0, 2.6, -11.0), 5.0, 2.4, gold, P.wood, 360, 0.42)
	rail(Vector3(-6.0, 0, 8.4), Vector3(1.2, 0, 5.4), P.wood); rail(Vector3(1.2, 0, 5.4), Vector3(8, 0, 4.0), P.wood); thing("wain", Vector3(6.6, 0, -2.6), 0.2); thing("barrel", Vector3(3.6, 0, -3.4)); thing("barrel", Vector3(2.8, 0, -3.5)); thing("woodpile", Vector3(9.6, 0, -3.6), 0.0, 1.5); lamp(Vector3(1.0, 0, -3.3), 3.0, 6.0); thing("signpost", Vector3(-5.4, 0, -0.6), 0.3); thing("milestone", Vector3(3.6, 0, 3.6), 0.1)
	grass(Vector3(-8, 0, 1), Vector2(9, 7), 260, 0.5, [Color("7a7038"), Color("8f7a3c"), Color("5f6030")]); grass(Vector3(8, 0, 2), Vector2(8, 5), 160, 0.5, [Color("7a7038"), Color("8f7a3c")])
	leafy(Vector3(9.6, -0.5, 7.0), 4.4, 2.6, [Color("0c080a"), Color("140c0c"), Color("20120e")], P.black, 300, 0.5)
	see(Vector3(-1.6, 0.7, 0.4), 23, 40, 21.5, 0.18); post.set_shader_parameter("vig", 0.4); air(24, 75, 1.12); walkers(Vector3(-1.6, 0, 1.9))
# ---------------------------------------------------------------- B: painted diorama
func b_kit(night: bool):
	if night: P = {stone = mat(1, "858094", "a19aa8", "5f7a62"), cope = mat(1, "a8a2b0", "8f8a9c", "6d8468"), land = mat(0, "8c8690", "aaa2a4", "41604a", "6a8a56", {"wet": 1.0}), slate = mat(2, "7a4c58", "9c6660"), wood = mat(3, "5c4038", "6e4c40"), dark = mat(3, "1c1620"), win = mat(4, "ffc36a", "", "", "", {"glow": 2.2}), wall = mat(3, "c9b698", "a8947e"), wall2 = mat(3, "a9a0a4", "8f8590"), hill = mat(6, "4a5a78", "5a6a84"), hill2 = mat(6, "6a7298", "7a80a4"), water = mat(5, "3a4a70", "7a88b0")}
	else: P = {stone = mat(1, "a89c8c", "c4b8a2", "8a9450"), cope = mat(1, "c8bca8", "b0a48e", "98a058"), land = mat(0, "c8a274", "e6c896", "7c9440", "b4b452", {"wet": 0.3}), slate = mat(2, "a8583c", "c87c4a"), wood = mat(3, "6e4a34", "805a3e"), dark = mat(3, "2a1c1c"), win = mat(4, "ffd890", "", "", "", {"glow": 0.7}), wall = mat(3, "f0dcb4", "d8bc90"), wall2 = mat(3, "dcc8a8", "c0a888"), hill = mat(6, "8aa45c", "a8b464"), hill2 = mat(6, "9ab0a4", "a8bcb0"), wheat = mat(6, "e8c25c", "d0a040"), thatch = mat(2, "c8a058", "a88044"), water = mat(5, "7ab0c0", "c0dce0")}
func plant(p: Vector3, r: float, night: bool, flowers := true):
	var g := [Color("22402f"), Color("34583a"), Color("4c7848"), Color("6e9854")] if night else [Color("3c6030"), Color("5c8436"), Color("84a640"), Color("b4c454")]
	bush(p, r, g, int(70 * r), 0.34); bush(p + Vector3(r * 0.9, 0, 0.35), r * 0.65, g, int(40 * r), 0.30)
	if flowers: 
		for i in int(26 * r): var a := rng.randf() * 6.28; leaves.append([Transform3D(Basis().scaled(Vector3.ONE * 0.13), p + Vector3(cos(a) * r * 1.0, r * rng.randf_range(0.2, 0.9), absf(sin(a)) * r * 0.9 + 0.1)), linear([Color("f0d0e0"), Color("e890a0"), Color("f8e8b0")][rng.randi() % 3]), Vector3(0, 0.6, 0.8)])
func b_night():
	b_kit(true); sun(Vector3(-0.62, 0.62, -0.10), Color(0.62, 0.76, 1.0), 1.0, 2.2); ambient(Color(0.42, 0.48, 0.80), 0.50); bloom(0.7, 0.75); mist(0.005, Color(0.50, 0.52, 0.80), 0.015)
	sky("26305e", "b093b4", Vector4(0.24, 0.05, 0.035, 0), "f4e4d0", 0.26)
	var g := [Color("1e3a34"), Color("2c5040"), Color("44704c"), Color("68905c")]; var rose := [Color("3c2844"), Color("5c3a54"), Color("8a5468"), Color("b47c80")]
	path([Vector2(-6, 14), Vector2(-3.4, 7), Vector2(0, 2)], 1.7); path([Vector2(0, 0), Vector2(-0.6, -5), Vector2(-0.6, -10), Vector2(3, -15), Vector2(10, -19), Vector2(13, -28)], 1.5); path([Vector2(0, 1), Vector2(8, 3), Vector2(15, 1), Vector2(19, -5)], 1.4); path([Vector2(-1, 1), Vector2(-10, 2.4), Vector2(-17, -2)], 1.3); path([Vector2(-17, -2), Vector2(-15, -11), Vector2(-7, -15), Vector2(-0.6, -13)], 1.1)
	discs = [Vector3(0.2, 0.8, 4.5), Vector3(-18, -3, 3.6), Vector3(19, -6, 3.4), Vector3(-1, -13, 3.0)]
	level([Vector2(-90, 60), Vector2(90, 60), Vector2(90, -90), Vector2(-90, -90)], -1, 0, P.land, P.stone)
	far_hill(Vector3(-30, -6, -70), Vector3(46, 13, 22), P.hill); far_hill(Vector3(32, -6, -78), Vector3(50, 16, 22), P.hill2); far_hill(Vector3(6, -8, -50), Vector3(34, 13, 14), P.hill)
	house(Vector3(-8.0, 0, -3.6), 5.6, 4.6, 4.3, 0.42, P.wall, P.wood, P.slate, {"all": true}); house(Vector3(8.2, 0, -3.4), 5.4, 4.6, 4.5, -0.42, P.wall2, P.wood, P.slate, {"side": -1, "door": 1.2, "odd": 1}); house(Vector3(-13.6, 0, -7.4), 5.0, 4.2, 4.2, 0.2, P.wall2, P.wood, P.slate); house(Vector3(13.6, 0, -9.6), 5.6, 4.4, 4.6, -0.2, P.wall, P.wood, P.slate)
	# the almonry gate, with rooms over the arch
	arch_wall(Vector3(-0.6, 0, -8.6), 7.6, 3.4, 2.2, 0, [[0.0, 1.35, 2.9]], P.stone); box(Vector3(-0.6, 3.4, -8.6), Vector3(7.8, 1.6, 2.6), 0, P.wall); roof(Vector3(-0.6, 5.0, -8.6), 7.8, 2.8, 1.9, 0, P.slate, P.wall)
	for i in 6: box(Vector3(-4.3 + i * 1.48, 3.4, -7.26), Vector3(0.18, 1.6, 0.1), 0, P.wood)
	for i in 5: box(Vector3(-3.56 + i * 1.48, 3.8, -7.27), Vector3(0.8, 0.8, 0.06), 0, P.win)
	box(Vector3(-0.6, 3.3, -7.3), Vector3(7.9, 0.2, 0.2), 0, P.wood); omni(Vector3(-0.6, 2.0, -7.0), Color(1, 0.68, 0.36), 2.6, 7, true); omni(Vector3(-0.6, 2.0, -12.0), Color(1, 0.68, 0.36), 3.0, 8)
	arch_wall(Vector3(-5.6, 0, -8.8), 3.0, 2.2, 0.6, 0.25, [], P.stone); arch_wall(Vector3(5.0, 0, -8.8), 3.6, 2.2, 0.6, -0.25, [], P.stone)
	tower(Vector3(6.6, 0, -19.0), 4.4, 9.5, P.stone, P.slate, P.cope, 9.0); house(Vector3(-7.0, 0, -18.4), 8, 4.6, 4.6, 0.1, P.wall, P.wood, P.slate); house(Vector3(0.5, 0, -20.0), 5, 4.4, 4.0, -0.1, P.wall2, P.wood, P.slate)
	house(Vector3(-22.4, 0, -6.6), 5.6, 4.4, 4.4, 0.7, P.wall, P.wood, P.slate); house(Vector3(-20, 0, 4.4), 5.6, 4.4, 4.4, 2.6, P.wall2, P.wood, P.slate); house(Vector3(22.8, 0, -10), 5.6, 4.4, 4.6, -0.7, P.wall2, P.wood, P.slate); house(Vector3(20.6, 0, 2.6), 5.6, 4.4, 4.2, -2.4, P.wall, P.wood, P.slate); house(Vector3(-12.6, 0, 9.6), 5.6, 4.4, 4.2, 2.8, P.wall, P.wood, P.slate); house(Vector3(8.4, 0, 11.4), 6, 4.4, 4.4, -2.9, P.wall2, P.wood, P.slate)
	thing("well", Vector3(-18, 0, -3)); thing("statue_a", Vector3(19, 0, -6), 0, 1.2)
	thing("wayside_shrine", Vector3(3.3, 0, -3.4), -0.25, 1.15); candles(Vector3(3.1, 0, -2.5), 3.0, 6.5, 9); lamp(Vector3(-6.2, 0, 1.0), 3.4, 8.0); lamp(Vector3(4.6, 0, 3.6), 2.6, 7.0, PI); lamp(Vector3(-15.6, 0, -0.6), 3.4, 8.0); lamp(Vector3(16.6, 0, -3.4), 3.4, 8.0); lamp(Vector3(2.0, 0, -13), 3.0, 8.0); lamp(Vector3(-6.4, 0, 7.4), 3.0, 8.0)
	for q in [[-5.0, -2.2, 0.8], [-6.6, -0.6, 0.7], [4.9, -4.6, 0.9], [6.2, -1.0, 0.8], [-3.9, -7.0, 0.7], [2.9, -7.0, 0.7], [-7.4, 4.6, 1.2], [7.6, 5.8, 1.1], [-11, 0.4, 0.8], [11.4, -0.6, 0.9], [-15.4, -6, 0.8], [16, -8.6, 0.8]]: plant(Vector3(q[0], 0, q[1]), q[2], true)
	leafy(Vector3(-4.6, 0, -12.4), 6.6, 2.8, g, P.wood, 520, 0.6); leafy(Vector3(11.0, 0, -13.6), 6.4, 2.8, g, P.wood, 460, 0.6); leafy(Vector3(-10.4, 0, -12), 6.0, 2.6, rose, P.wood, 420, 0.6)
	for q in [[-26, -14], [-22, -18], [-14, -22], [14, -24], [20, -20], [26, -14], [27, -1], [-28, 0], [-26, 8], [-18, 13], [15, 12], [25, 8], [1, 16], [-4, -26], [10, -30], [-20, -30], [22, -34], [-34, -24], [34, -26]]: leafy(Vector3(q[0], 0, q[1]), rng.randf_range(5, 7), rng.randf_range(2.3, 3.2), g if rng.randf() < 0.7 else rose, P.wood, 240, 0.8)
	graves(Vector3(9.6, 0, -24), Vector2(5, 2), 12)
	var gr := [Color("3c6248"), Color("54784c"), Color("6e8c54"), Color("2c4c40")]; grass(Vector3(-6, 0, 3), Vector2(6, 7), 900, 0.45, gr); grass(Vector3(7, 0, 2), Vector2(6, 7), 900, 0.45, gr); grass(Vector3(0, 0, -12), Vector2(24, 14), 1400, 0.5, gr)
	see(Vector3(0.2, 0.8, 0.4), 21, 44, 20.5, 0.21); post.set_shader_parameter("vig", 0.35); air(22, 80, 1.1); fight(Vector3(-0.6, 0, 1.3))
func b_day():
	b_kit(false); sun(Vector3(-0.42, 0.60, 0.55), Color(1.0, 0.86, 0.62), 1.75, 2.0); ambient(Color(0.56, 0.68, 1.0), 0.52); bloom(0.3, 0.9); mist(0.0025, Color(0.95, 0.92, 0.9), 0.02)
	sky("7fb4d8", "fbe6bc", Vector4(0.2, 0.0, 0.0, 0), "fff6e0", 0.24)
	var red := [Color("7a3420"), Color("a84c24"), Color("d4742c"), Color("eca03c"), Color("f8cc60")]; var g := [Color("48682c"), Color("6c8c34"), Color("98ac3c"), Color("c4c850")]; var rust := [Color("702c28"), Color("983c2c"), Color("c45c34"), Color("e08848")]
	path([Vector2(-9, 13), Vector2(-4, 6), Vector2(-1.2, 1.6), Vector2(1.6, -3), Vector2(0.6, -8), Vector2(-4, -13), Vector2(-2, -20), Vector2(6, -27), Vector2(4, -38)], 1.8); path([Vector2(1, -2), Vector2(7, -1), Vector2(14, 2)], 1.4); discs = [Vector3(-1.4, 0.6, 3.6)]
	level([Vector2(-140, 60), Vector2(140, 60), Vector2(140, -120), Vector2(-140, -120)], -1, 0, P.land, P.stone)
	far_hill(Vector3(-40, -6, -80), Vector3(60, 19, 26), P.hill); far_hill(Vector3(40, -7, -86), Vector3(60, 24, 24), P.hill2); far_hill(Vector3(14, -7, -56), Vector3(34, 13.5, 14), P.hill); far_hill(Vector3(-22, -5, -52), Vector3(26, 10, 12), P.wheat)
	level([Vector2(8, -9), Vector2(34, -14), Vector2(36, -34), Vector2(12, -30)], -0.1, 0.06, P.wheat, P.wheat); level([Vector2(-34, 0), Vector2(-13, -8), Vector2(-14, -28), Vector2(-40, -30)], -0.1, 0.06, P.wheat, P.wheat)
	house(Vector3(-7.4, 0, -4.4), 7.4, 5.0, 5.0, 0.36, P.wall, P.wood, P.slate, {"all": true, "door": 1.6}); thing("inn_sign", Vector3(-3.2, 0, -2.6), 0.2); house(Vector3(-13.6, 0, -9.0), 5.0, 4.4, 4.0, 0.2, P.wall2, P.wood, P.slate)
	# the barn: broad, low eaves, open doors
	var b := Vector3(9.4, 0, -9.0); arch_wall(b + Vector3(-0.6, 0, 2.4), 7.6, 3.2, 0.3, -0.26, [[0.0, 1.3, 2.9]], P.wood); box(b, Vector3(7.4, 3.2, 4.4), -0.26, P.wood); box(b + Vector3(-0.58, 0, 2.2), Vector3(2.7, 3.0, 0.12), -0.26, P.dark); roof(b + Vector3(0, 3.2, 0), 7.6, 5.0, 3.2, -0.26, P.thatch, P.wood)
	arch_wall(Vector3(3.4, 0, -13.6), 5.0, 1.0, 0.5, 0.1, [], P.stone); arch_wall(Vector3(-6.4, 0, 1.6), 4.0, 0.9, 0.5, -0.6, [], P.stone); arch_wall(Vector3(5.8, 0, 3.4), 4.4, 0.9, 0.5, 0.35, [], P.stone); tower(Vector3(-13, 0, -34), 4.4, 9, P.stone, P.slate, P.cope, 0)
	for q in [[-4.4, -1.4, 0.8], [-8.4, 0.0, 0.8], [4.2, -5.4, 0.8], [7.6, 4.6, 1.0], [-7.8, 4.2, 1.1], [3.2, 5.6, 0.7], [-2.2, -6.6, 0.8]]: plant(Vector3(q[0], 0, q[1]), q[2], false)
	leafy(Vector3(4.6, 0, -11.6), 6.4, 2.8, red, P.wood, 560, 0.55); leafy(Vector3(-3.4, 0, -9.6), 6.0, 2.5, g, P.wood, 460, 0.55); leafy(Vector3(-11.6, 0, 1.0), 6.4, 3.0, rust, P.wood, 560, 0.55); leafy(Vector3(12.8, 0, -2.6), 6.0, 2.6, red, P.wood, 520, 0.55)
	for q in [[-8, -18], [-5, -20], [2, -19], [5, -21], [10, -34], [14, -36], [-10, -27], [-20, -34], [-24, -36], [20, -40], [24, -38], [0, -32], [30, -30]]: leafy(Vector3(q[0], 0, q[1]), rng.randf_range(5, 7), rng.randf_range(2.2, 3.0), [red, g, rust][rng.randi() % 3], P.wood, 240, 0.8)
	for i in 14: thing("hay_rick", Vector3(11 + (i % 5) * 4.2 + rng.randf(), 0, -14 - (i / 5) * 4.6), rng.randf(), 0.8)
	thing("wain", Vector3(4.4, 0, -4.4), 0.5, 1.0); thing("pumpkins", Vector3(5.2, 0, 1.2), 0.3, 1.2); thing("barrel", Vector3(-4.6, 0, -2.2)); thing("milestone", Vector3(1.8, 0, 2.6), -0.2); thing("signpost", Vector3(2.8, 0, -0.6), 0.2)
	var gr := [Color("6c8c38"), Color("8ca444"), Color("b0b850"), Color("d0bc58")]; grass(Vector3(-7, 0, 4), Vector2(7, 7), 1000, 0.5, gr); grass(Vector3(7, 0, 3), Vector2(8, 8), 1100, 0.5, gr); grass(Vector3(0, 0, -14), Vector2(26, 14), 1800, 0.55, gr)
	see(Vector3(0.0, 0.8, 0.8), 22, 44, 20.5, 0.19); post.set_shader_parameter("vig", 0.2); air(24, 90, 1.0); walkers(Vector3(-2.6, 0, 1.9))
# ---------------------------------------------------------------- C: illuminated woodcut
func c_kit(night: bool):
	if night: P = {stone = mat(1, "4a4f7e", "7f86b4", "2a2d52"), cope = mat(1, "8d94c0", "a2a9d0", "4a4f7e"), land = mat(0, "a9add0", "7d82ac", "2b2f58", "464c80"), slate = mat(2, "d2452c", "d2452c", "7c1f22"), wood = mat(3, "23264a"), dark = mat(3, "0c0c1c"), win = mat(4, "ffcf6a", "", "", "", {"glow": 1.1}), wall = mat(3, "e6dcc4"), pale = mat(3, "e6dcc4"), red = mat(3, "d2452c"), hill = mat(6, "343a6c"), hill2 = mat(6, "454c84"), black = mat(3, "0c0c1c"), tree = mat(3, "3d4680"), water = mat(5, "1c2048", "8d94c0")}
	else: P = {stone = mat(1, "d9b77c", "f0dcae", "a87a44"), cope = mat(1, "f0dcae", "f6e8c4", "c89c5c"), land = mat(0, "f4e6c2", "d8b880", "dca548", "b87a2c"), slate = mat(2, "c03a24", "c03a24", "7a1c18"), wood = mat(3, "6c3a26"), dark = mat(3, "24140f"), win = mat(4, "3a2018", "", "", "", {"glow": 0.4}), wall = mat(3, "f6ead0"), pale = mat(3, "f6ead0"), red = mat(3, "c03a24"), hill = mat(6, "e2b45c"), hill2 = mat(6, "eccb84"), black = mat(3, "24140f"), tree = mat(3, "d8602c"), tree2 = mat(3, "7c7a34"), water = mat(5, "78a0a0", "e8e4c8")}
func banner(p: Vector3, w: float, h: float):
	put(pulled(PackedVector2Array([Vector2(-w / 2, 0), Vector2(w / 2, 0), Vector2(w / 2, -h), Vector2(0, -h + w * 0.55), Vector2(-w / 2, -h)]), 0.06), P.red, at(p)); beam(p + Vector3(-w * 0.65, 0, 0), p + Vector3(w * 0.65, 0, 0), 0.1, P.black)
func c_turret(p: Vector3, w: float, h: float): box(p, Vector3(w, h, w), 0, P.stone); box(p + Vector3(0, h - 0.5, 0), Vector3(w + 0.5, 0.5, w + 0.5), 0, P.cope); spire(p + Vector3(0, h, 0), w + 0.6, w * 1.5, 0, P.slate); box(p + Vector3(0, h * 0.55, w / 2 + 0.02), Vector3(0.5, 1.1, 0.08), 0, P.win)
func c_night():
	c_kit(true); sun(Vector3(-0.60, 0.66, 0.42), Color(0.92, 0.92, 1.0), 0.62, 0.0); ambient(Color(0.66, 0.68, 1.0), 0.26)
	sky("1a1c40", "565d98", Vector4(0.66, 0.10, 0.07, 0), "f2e6c8", 0.34); for q in [["layers", 60.0], ["lay0", 26.0], ["vig", 0.15], ["ink", col("0a0a18")]]: post.set_shader_parameter(q[0], q[1])
	path([Vector2(-1, 14), Vector2(0, 5), Vector2(0, -6), Vector2(0, -22)], 2.3); path([Vector2(-20, 2.6), Vector2(20, 2.6)], 1.8); path([Vector2(-20, 2.6), Vector2(-22, -10), Vector2(-12, -20), Vector2(0, -20)], 1.5); path([Vector2(20, 2.6), Vector2(22, -10)], 1.6); discs = [Vector3(0, 0.6, 5.0), Vector3(-21, 1, 4.6), Vector3(22, -12, 5.0), Vector3(0, -21, 4.4)]
	level([Vector2(-90, 60), Vector2(90, 60), Vector2(90, -90), Vector2(-90, -90)], -2, -0.02, P.land, P.stone)
	far_hill(Vector3(-34, -4, -64), Vector3(44, 9, 16), P.hill); far_hill(Vector3(38, -4, -74), Vector3(50, 11, 16), P.hill2); far_hill(Vector3(0, -6, -52), Vector3(30, 9, 12), P.hill)
	# the stage: two steps up to a wall with three gates
	level([Vector2(-9.5, -9), Vector2(9.5, -9), Vector2(9.5, -3.2), Vector2(-9.5, -3.2)], -0.1, 0.34, P.cope, P.stone); level([Vector2(-8.8, -9), Vector2(8.8, -9), Vector2(8.8, -3.8), Vector2(-8.8, -3.8)], 0.3, 0.68, P.cope, P.stone)
	arch_wall(Vector3(0, 0.68, -6.6), 12.0, 4.4, 1.4, 0, [[-3.9, 0.9, 2.5], [0.0, 1.5, 3.5], [3.9, 0.9, 2.5]], P.stone, true); c_turret(Vector3(-7.2, 0.3, -6.6), 2.8, 5.6); c_turret(Vector3(7.2, 0.3, -6.6), 2.8, 5.6)
	banner(Vector3(-2.3, 4.3, -5.82), 1.0, 2.2); banner(Vector3(2.3, 4.3, -5.82), 1.0, 2.2)
	tower(Vector3(-3.6, 0, -27), 5.0, 11.0, P.stone, P.slate, P.cope, 0)
	thing("wayside_shrine", Vector3(-5.6, 0.0, -1.7), 0.25, 1.2); candles(Vector3(-5.4, 0, -0.8), 2.0, 4.0, 7); lamp(Vector3(5.2, 0, -1.6), 2.2, 4.6, PI, false)
	graves(Vector3(9.4, 0, 0.4), Vector2(1.7, 1.2), 5); graves(Vector3(-10, 0, 0), Vector2(1.6, 1.0), 4)
	for q in [[-10.6, -2.6, 4.6, 1.8], [11.0, -2.4, 4.8, 1.9], [-13, -5, 5.4, 2.1], [13.6, -5.4, 5.6, 2.1], [-9, 8, 4, 1.7], [9, 8.4, 4, 1.7], [-28, -4, 5, 2], [-28, 4, 5, 2], [-15, -13, 5, 2], [-6, -15, 5, 2], [7, -16, 5, 2], [11, -20, 5.4, 2.1], [29, -10, 5, 2], [28, -17, 5, 2], [15, -14, 5, 2], [27, 3, 5, 2], [-20, -24, 5, 2], [8, -28, 5, 2], [-12, -30, 5, 2], [20, -26, 5, 2], [14, 10, 4.6, 1.9], [-16, 10, 4.6, 1.9]]: inked(Vector3(q[0], 0, q[1]), q[2], q[3], P.tree, P.black)
	for s in [-1, 1]: arch_wall(Vector3(-21 + s * 3.4, 0, -4.4), 2.6, 3.4, 0.7, 0, [], P.stone, true)
	arch_wall(Vector3(-21, 0, -4.4), 4.2, 5.0, 0.8, 0, [[0.0, 1.3, 3.6]], P.stone); thing("bell_frame", Vector3(-21, 0, 1.0), 0, 1.0); arch_wall(Vector3(22, 0, -18), 9, 5, 0.9, 0, [[-2.6, 1.0, 3.2], [0.0, 1.0, 3.2], [2.6, 1.0, 3.2]], P.stone); thing("angel", Vector3(22, 0, -13), 0, 1.3); pass
	see(Vector3(0.0, 0.8, 0.4), 21, 42, 21.0, 0.22); fight(Vector3(-0.2, 0, 1.2))
func c_day():
	c_kit(false); sun(Vector3(-0.60, 0.62, 0.45), Color(1.0, 0.98, 0.92), 0.62, 0.0); ambient(Color(0.95, 0.76, 0.66), 0.34)
	sky("e8a850", "fbeecb", Vector4(0.41, 0.09, 0.06, 0), "d2452c", 0.32); for q in [["layers", 60.0], ["lay0", 26.0], ["vig", 0.0], ["ink", col("22120e")]]: post.set_shader_parameter(q[0], q[1])
	path([Vector2(-22, 6), Vector2(-6, 2.6), Vector2(2, 1.0), Vector2(9, -2), Vector2(12, -9), Vector2(8, -18), Vector2(-2, -26), Vector2(-4, -44)], 2.2); path([Vector2(1, 0), Vector2(1, -6)], 1.9); discs = [Vector3(0.5, 0.6, 4.0)]
	level([Vector2(-120, 60), Vector2(120, 60), Vector2(120, -120), Vector2(-120, -120)], -2, -0.02, P.land, P.stone)
	far_hill(Vector3(-36, -4, -66), Vector3(46, 13, 16), P.hill); far_hill(Vector3(38, -4, -76), Vector3(50, 17, 16), P.hill2); far_hill(Vector3(4, -6, -56), Vector3(30, 12, 12), P.hill)
	# the barn as a stage front
	var b := Vector3(1.0, 0, -8.6); box(b + Vector3(0, 0, -1.0), Vector3(9.0, 3.2, 5.0), 0, P.wall); arch_wall(b + Vector3(0, 0, 1.75), 9.0, 3.2, 0.4, 0, [[0.0, 1.7, 3.0]], P.wall); box(b + Vector3(0, 0, 1.6), Vector3(3.6, 3.1, 0.1), 0, P.dark)
	put(pulled(PackedVector2Array([Vector2(-4.5, 0), Vector2(4.5, 0), Vector2(0, 4.4)]), 5.4), P.wall, at(b + Vector3(0, 3.2, -0.7))); roof(b + Vector3(0, 3.2, -0.9), 6.4, 9.0, 4.4, PI / 2, P.slate)
	for x in [-4.4, -2.0, 2.0, 4.4]: box(b + Vector3(x, 0, 2.0), Vector3(0.24, 3.2, 0.14), 0, P.wood)
	box(b + Vector3(0, 3.1, 2.02), Vector3(9.2, 0.26, 0.16), 0, P.wood); beam(b + Vector3(-2.4, 3.3, 2.04), b + Vector3(0, 6.0, 2.04), 0.2, P.wood); beam(b + Vector3(2.4, 3.3, 2.04), b + Vector3(0, 6.0, 2.04), 0.2, P.wood); box(b + Vector3(0, 4.2, 2.02), Vector3(1.0, 1.1, 0.1), 0, P.dark)
	house(Vector3(-9.6, 0, -8.4), 6.0, 4.6, 4.6, 0.0, P.wall, P.wood, P.slate, {"all": true, "base": P.stone}); thing("inn_sign", Vector3(-6.0, 0, -5.4)); arch_wall(Vector3(9.6, 0, -8.0), 5.0, 2.4, 0.7, 0, [[0.0, 1.2, 0.0001]] if false else [], P.stone, true)
	tower(Vector3(12.4, 0, -30), 4.6, 10.0, P.stone, P.slate, P.cope, 0)
	for q in [[-6.0, -3.4, 4.0, 1.5, 0], [6.9, -5.0, 4.4, 1.6, 0], [9.6, 1.6, 4.4, 1.8, 1], [-14, -4, 5.4, 2.1, 0], [15, -5, 5.4, 2.1, 0], [-10, 7.6, 4, 1.7, 1], [9, 8.4, 4, 1.7, 0], [-15, -14, 5, 2, 1], [-4, -18, 5, 2, 0], [3, -17, 5, 2, 1], [17, -14, 5, 2, 0], [-9, -26, 5, 2, 0], [20, -26, 5, 2, 1]]: inked(Vector3(q[0], 0, q[1]), q[2], q[3], P.tree if q[4] == 0 else P.tree2, P.black)
	thing("hay_rick", Vector3(7.6, 0, -1.4) , 0.2, 0.75)
	thing("wain", Vector3(5.4, 0, -3.6), -0.2); rail(Vector3(3.4, 0, 5.4), Vector3(10.6, 0, 3.4), P.wood); thing("pumpkins", Vector3(-3.4, 0, -4.2), 0, 1.4)
	see(Vector3(0.0, 0.8, 0.8), 21, 42, 21.0, 0.21); walkers(Vector3(-2.4, 0, 1.9))

func walkers(c: Vector3):      # by day: the warden on the road, two sheaves that hop and one with a rake
	foe("warden_ice" if false else "warden", c, c + Vector3(1, 0, -0.18), "", 0, 3.2); k.follow(actors[0].id)
	foe("stookling", c + Vector3(4.4, 0, 0.2), c, "", 0, 0.9); foe("stookling", c + Vector3(5.6, 0, -1.2), c, "", 0, 0.9); foe("stookling", c + Vector3(5.9, 0, 0.7), c, "", 0, 0.9); foe("gleaner", c + Vector3(7.0, 0, -0.9), c, "", 0, 0.8)
	var o := omni(c + Vector3(-0.5, 2.1, 1.1), Color(1.0, 0.92, 0.8), 0.6, 3.0); o.light_volumetric_fog_energy = 0.0
func foe(name: String, p: Vector3, to: Vector3, act := "", when := 0.0, walk := 0.0): actors.append({id = k.spawn(name, p, atan2(to.x - p.x, to.z - p.z)), p = p, yaw = atan2(to.x - p.x, to.z - p.z), act = act, when = when, walk = walk})
# The same fight in all three: the warden in the middle of a blow, six of the dead, one mourner's reach marked on the ground.
func fight(c: Vector3):
	warden = 0; foe("warden", c, c + Vector3(1, 0, -0.45), "light_a", 0.23); k.follow(actors[0].id)
	foe("gaunt", c + Vector3(1.5, 0, -0.55), c, "hit", 0.10); foe("gaunt", c + Vector3(1.0, 0, -1.7), c, "claw", 0.35); foe("gaunt", c + Vector3(-4.6, 0, 0.7), c, "", 0, 1.4); foe("gaunt", c + Vector3(3.3, 0, 0.9), c, "", 0, 1.4)
	foe("mourner", c + Vector3(3.2, 0, -1.4), c, "reap", 0.55); foe("penitent", c + Vector3(-3.1, 0, -2.1), c, "thrust", 0.6)
	var o := omni(c + Vector3(-0.5, 2.1, 1.1), Color(1.0, 0.86, 0.68), [2.6, 1.1, 0.5][look - 1], 3.2); o.light_volumetric_fog_energy = 0.0
	warns.append([0, 1.55, 0.0, c + Vector3(-2.2, 0.02, 0.15), 0.0, 1.0, 0.62]); numbers.append([actors[1].p + Vector3(0, 2.1, 0), "38"]) 
var warns := []
var numbers := []
func plan(): see(Vector3(5, -1, -2) if look == 1 else (Vector3(0.5, 0, -5) if look == 2 else Vector3(0.5, 0, -7)), 48, 20, 56 if look == 1 else 60, 0.0); post.set_shader_parameter("layers", 0.0); post.set_shader_parameter("gain", 1.5 if look == 1 else 1.15); post.set_shader_parameter("plan", 1.0); env.volumetric_fog_enabled = false; P.water.set_shader_parameter("glow", 0.0)
func play():
	var T := float(arg.get("t", "1.4")); var dt := 1.0 / 30; var n := int(T / dt)
	for i in n:
		var left := T - i * dt
		for a in actors:
			var fwd := Vector3(sin(a.yaw), 0, cos(a.yaw)); k.place(a.id, a.p - fwd * a.walk * left, a.yaw)
			if a.act != "" and left <= a.when: k.act(a.id, a.act, 1.0); a.act = ""
		for w in warns:
			if w.size() == 7 and left <= w[6]: k.warn(w[0], w[1], w[2], w[3], w[4], w[5]); w.append(1)
		if left <= 0.12 and numbers.size() > 0: k.number(numbers[0][0], numbers[0][1], 1); numbers.clear()
		for f in flames: k.flame(f[0], f[1], f[2], f[0].x * 3.1)
		k.advance(dt); k.hud(shot != "layout", 0.7, 5 if not day else 11, dt)
