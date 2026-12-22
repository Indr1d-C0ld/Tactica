extends Node3D
## Mappa 3D ruotabile in vera pixel art: il terreno è dipinto dal motore Rust
## (client-ext/src/paint.rs) nella prospettiva isometrica 2:1, un disegno per
## ognuna delle quattro viste. A ingrandimento 1 una casella è un rombo di 32x16
## pixel, un livello è alto 10 pixel e gli sprite sono in scala 1:1; la
## telecamera si aggancia ai pixel dello schermo e lo zoom va per numeri interi.

const UI := preload("res://scripts/ui.gd")
const Sprites := preload("res://scripts/sprites.gd")
const Art := preload("res://scripts/art.gd")
const Items := preload("res://scripts/items.gd")
## Il motore che dipinge il terreno (`TacticaEngine.paint_terrain`).
var painter: TacticaEngine
var DECOR_TEX: Texture2D = Art.tex("decor")
var _decor_rects: Dictionary = {}
var _biome := "meadow"
var OVERLAY_TEX: Texture2D = Art.tex("terrain")
const ANIM_SHADER := preload("res://shaders/animated_tile.gdshader")
## Effetti in pixel art: la tela la disegna il motore Rust (client-ext/src/fx.rs).
var fx := TacticaFx.new()
var _fx_origin := Vector2.INF
var _fx_mag := 0
var _aura_t := 0.0
## Campi sulle caselle (fiamme, ghiaccio, bruma...): atlante animato.
const FIELD_ORDER := ["Fire", "Ice", "Mist", "Miasma", "Holy", "Thorns"]
var _field_tex: Texture2D
var _field_frames := 8
var _field_mesh := ImmediateMesh.new()
var _field_mat := StandardMaterial3D.new()
var _field_nodes: Array = []

## Pixel dello schermo per unità di mondo a ingrandimento 1: la diagonale di una
## casella è larga 32 pixel.
const UNIT := 32.0 / sqrt(2.0)
const ISO := 30.0  # inclinazione che dà linee 2:1
const LEVEL := 10.0 / (UNIT * 0.8660254)
const PX := 1.0 / UNIT  # dimensione di un pixel degli sprite in unità di mondo
const SUNK := 0.3 * LEVEL  # acqua e lava stanno sotto il bordo delle sponde
const DIR_VEC := {"N": Vector3(0, 0, -1), "E": Vector3(1, 0, 0), "S": Vector3(0, 0, 1), "W": Vector3(-1, 0, 0)}

const STATUS_COLORS := {
	"poison": Color(0.45, 0.85, 0.3), "sleep": Color(0.55, 0.65, 1.0), "silence": Color(0.95, 0.95, 0.95),
	"slow": Color(0.7, 0.5, 0.3), "root": Color(0.25, 0.55, 0.25), "haste": Color(1.0, 0.85, 0.2),
	"aegis": Color(0.4, 0.9, 1.0), "regen": Color(1.0, 0.55, 0.75), "burden": Color(0.55, 0.45, 0.4),
	"flight": Color(0.75, 1.0, 0.9), "burn": Color(1.0, 0.45, 0.15), "wet": Color(0.25, 0.6, 1.0),
	"frozen": Color(0.65, 0.95, 1.0), "blind": Color(0.4, 0.3, 0.5), "fury": Color(1.0, 0.2, 0.2),
	"weak": Color(0.6, 0.6, 0.65), "broken": Color(0.8, 0.75, 0.6), "marked": Color(1.0, 0.3, 0.5),
	"veil": Color(0.8, 0.6, 1.0), "focus": Color(0.95, 0.5, 1.0), "doom": Color(0.6, 0.1, 0.8),
	"blight": Color(0.5, 0.6, 0.15), "shadow": Color(0.35, 0.3, 0.55),
}
const WALK := 5.5  # caselle al secondo
const PITCH_MIN := 20.0
const PITCH_MAX := 70.0
const MAG_MAX := 4

var w := 0
var h := 0
var tiles: Array = []
var active := -1
## Indice del campione nemico (missioni di caccia), -1 se assente.
var champion := -1
var highlight := {}
var area := {}
var hover := Vector2i(-1, -1)
var time := 0.0
var anim := {}
var floats: Array = []
## Fumetti sopra le unità: {unit, text, t, until}.
var bubbles: Array = []

var yaw := 45.0
var yaw_target := 45.0
var pitch := ISO
## Ingrandimento intero (1 = un pixel del disegno per pixel dello schermo).
var mag := 1
var zoom := 24.0  # altezza inquadrata, in unità di mondo
var pan := Vector3.ZERO
## Parte della SubViewport non coperta dai pannelli e dimensione della SubViewport.
var frame := Rect2()
var vp_size := Vector2.ZERO

var cam: Camera3D
var _terrain: MeshInstance3D
var _animated: MeshInstance3D
var _overlay: MeshInstance3D
var _overlay_mesh := ImmediateMesh.new()
var _overlay_mat := StandardMaterial3D.new()
var _decor := Node3D.new()
## Decorazioni: {sprite, tile, base (piede), size (nel mondo), alpha, goal}.
var _plants: Array = []
## Opacità di una decorazione che copre qualcosa che serve vedere.
const GHOST := 0.22
var _plants_key := 0
var _arrow: Sprite3D
var _nodes := {}  # indice unità -> {sprite, shadow, pos}
var _ground_mat := StandardMaterial3D.new()
var _liquid_mat := ShaderMaterial.new()
## Terreno dipinto per ogni vista (0-3): {mesh, tex, amesh, atex}.
var _paints := {}
var _view_q := -1
## Vista per cui sono stati posati i pixel di decorazioni e oggetti.
var _placed := []

var units: Array = []:
	set(value):
		units = value
		_sync_units()
## Oggetti a terra (dallo snapshot): sacchetti colorati per rarità sulle caselle.
var loot: Array = []:
	set(value):
		loot = value
		_sync_loot()
var _loot_nodes: Array = []
## Campi attivi, dallo snapshot: [{pos, kind, turns}].
var fields: Array = []:
	set(value):
		fields = value
		_sync_fields()


func _ready() -> void:
	var f := FileAccess.open("res://assets/decor.json", FileAccess.READ)
	if f != null:
		_decor_rects = JSON.parse_string(f.get_as_text())
	cam = Camera3D.new()
	cam.projection = Camera3D.PROJECTION_ORTHOGONAL
	cam.size = zoom
	cam.near = 0.1
	cam.far = 300.0
	var env := Environment.new()
	# Sfondo trasparente: dietro la scena c'è il fondale in pixel-art.
	env.background_mode = Environment.BG_CLEAR_COLOR
	cam.environment = env
	add_child(cam)

	# Il terreno dipinto: alfa a soglia per i bordi frastagliati nel vuoto.
	_ground_mat.shading_mode = BaseMaterial3D.SHADING_MODE_UNSHADED
	_ground_mat.texture_filter = BaseMaterial3D.TEXTURE_FILTER_NEAREST
	_ground_mat.transparency = BaseMaterial3D.TRANSPARENCY_ALPHA_SCISSOR
	_ground_mat.cull_mode = BaseMaterial3D.CULL_DISABLED
	_terrain = MeshInstance3D.new()
	_terrain.material_override = _ground_mat
	add_child(_terrain)
	_liquid_mat.shader = ANIM_SHADER
	_animated = MeshInstance3D.new()
	_animated.material_override = _liquid_mat
	add_child(_animated)

	_overlay_mat.shading_mode = BaseMaterial3D.SHADING_MODE_UNSHADED
	_overlay_mat.vertex_color_use_as_albedo = true
	_overlay_mat.transparency = BaseMaterial3D.TRANSPARENCY_ALPHA
	_overlay_mat.cull_mode = BaseMaterial3D.CULL_DISABLED
	_overlay_mat.render_priority = 1
	_overlay_mat.albedo_texture = _marks_texture()
	_overlay_mat.texture_filter = BaseMaterial3D.TEXTURE_FILTER_NEAREST
	_overlay = MeshInstance3D.new()
	_overlay.mesh = _overlay_mesh
	_overlay.material_override = _overlay_mat
	add_child(_overlay)
	add_child(_decor)
	var fa: Dictionary = TacticaFx.field_atlas()
	_field_tex = ImageTexture.create_from_image(fa["image"])
	_field_frames = int(fa["frames"])
	_field_mat.shading_mode = BaseMaterial3D.SHADING_MODE_UNSHADED
	_field_mat.transparency = BaseMaterial3D.TRANSPARENCY_ALPHA
	_field_mat.cull_mode = BaseMaterial3D.CULL_DISABLED
	_field_mat.albedo_texture = _field_tex
	_field_mat.texture_filter = BaseMaterial3D.TEXTURE_FILTER_NEAREST
	var ground := MeshInstance3D.new()
	ground.mesh = _field_mesh
	ground.material_override = _field_mat
	add_child(ground)

	_arrow = _sprite(OVERLAY_TEX, Rect2(64, 192, 32, 32))
	_arrow.visible = false
	add_child(_arrow)


func _sprite(tex: Texture2D, region: Rect2) -> Sprite3D:
	var s := Sprite3D.new()
	s.texture = tex
	s.region_enabled = true
	s.region_rect = region
	s.pixel_size = PX
	s.scale.y = _stretch()
	s.billboard = BaseMaterial3D.BILLBOARD_FIXED_Y
	s.shaded = false
	s.texture_filter = BaseMaterial3D.TEXTURE_FILTER_NEAREST
	s.alpha_cut = SpriteBase3D.ALPHA_CUT_DISCARD
	return s


## Gli sprite stanno in piedi: la vista dall'alto li accorcerebbe, quindi si
## allungano di altrettanto e sullo schermo ogni pixel resta quadrato.
func _stretch() -> float:
	return 1.0 / cos(deg_to_rad(pitch))


## Sposta un punto del mondo sul pixel intero più vicino dello schermo.
func _snap(world: Vector3) -> Vector3:
	var p := cam.unproject_position(world)
	var d := (p.round() - p) * zoom / maxf(1.0, vp_size.y)
	var b := cam.global_transform.basis
	return world + b.x * d.x - b.y * d.y


## Piede di uno sprite alto `px` pixel -> posizione del suo centro.
func _stand(foot: Vector3, px: float) -> Vector3:
	return _snap(foot) + Vector3(0, px * PX * 0.5 * _stretch(), 0)


## Segni sulle caselle, disegnati nel rombo di 32x16: evidenziazione, area
## d'effetto, cursore, ombra e anello della squadra.
func _marks_texture() -> ImageTexture:
	var img := Image.create_empty(32 * 5, 16, false, Image.FORMAT_RGBA8)
	for y in 16:
		for x in 32:
			var a := (x + 0.5 - 16.0) / 16.0
			var b := (y + 0.5) / 8.0
			var u := (a + b) / 2.0
			var v := (b - a) / 2.0
			var e := minf(minf(u, 1.0 - u), minf(v, 1.0 - v))  # distanza dal bordo
			if e < 0.0:
				continue
			var line := e < 0.075
			var inner := e >= 0.075 and e < 0.15
			# 0: riempimento con riflesso diagonale e doppio bordo.
			var sheen := 0.66 if (x + y) % 8 < 2 else 0.52
			img.set_pixel(x, y, Color(1, 1, 1, 0.95) if line else Color(0.8, 0.8, 0.8, 0.4 if inner else sheen))
			# 1: area d'effetto, a scacchi di pixel.
			img.set_pixel(32 + x, y, Color(1, 1, 1, 0.95) if line else Color(1, 1, 1, 0.62 if (x / 2 + y) % 2 == 0 else 0.3))
			# 2: cursore, quattro angoli.
			var near_corner := (absf(a) < 0.26) or (absf(b - 1.0) < 0.26)
			if e < 0.13 and near_corner:
				img.set_pixel(64 + x, y, Color(1, 1, 1, 1) if line else Color(0.25, 0.15, 0.1, 0.8))
			# 3: ombra. 4: anello della squadra.
			var d := Vector2(a, b - 1.0).length()
			if d < 0.6:
				img.set_pixel(96 + x, y, Color(0.03, 0.02, 0.1, 0.5 if d < 0.46 else 0.28))
			if d >= 0.6 and d < 0.74:
				img.set_pixel(128 + x, y, Color(1, 1, 1, 1))
	return ImageTexture.create_from_image(img)


# ------------------------------------------------------------------ mappa

func set_map(map: Dictionary) -> void:
	w = int(map["width"])
	h = int(map["height"])
	tiles = map["tiles"]
	_paints.clear()
	_view_q = -1
	_placed = []
	mag = 1
	zoom = _zoom_for(mag)
	_show_view()
	_grow_plants()
	_place_camera()
	_sync_units()


func _zoom_for(m: int) -> float:
	return maxf(1.0, vp_size.y) / (UNIT * m)


## Terreno per la vista più vicina alla rotazione attuale; le altre tre si
## dipingono con calma nei fotogrammi seguenti.
func _show_view() -> void:
	var q := posmod(roundi((yaw - 45.0) / 90.0), 4)
	if q == _view_q:
		if Engine.get_process_frames() % 12 == 0:
			for k in 4:
				if not _paints.has(k):
					_paint(k)
					break
		return
	_view_q = q
	if not _paints.has(q):
		_paint(q)
	var v: Dictionary = _paints.get(q, {})
	if v.is_empty():
		return
	_terrain.mesh = v["mesh"]
	_ground_mat.albedo_texture = v["tex"]
	_animated.mesh = v["amesh"]
	_liquid_mat.set_shader_parameter("atlas", v["atex"])


func _paint(q: int) -> void:
	if painter == null:
		return
	var d: Dictionary = painter.paint_terrain(q, LEVEL)
	if not d.has("image"):
		return
	_biome = str(d["biome"])
	_liquid_mat.set_shader_parameter("frames", float(d["frames"]))
	_paints[q] = {"mesh": _mesh_of(d["verts"], d["uvs"]), "tex": ImageTexture.create_from_image(d["image"]),
		"amesh": _mesh_of(d["anim_verts"], d["anim_uvs"]), "atex": ImageTexture.create_from_image(d["anim_image"])}


func _mesh_of(verts: PackedVector3Array, uvs: PackedVector2Array) -> ArrayMesh:
	if verts.is_empty():
		return null
	var arr := []
	arr.resize(Mesh.ARRAY_MAX)
	arr[Mesh.ARRAY_VERTEX] = verts
	arr[Mesh.ARRAY_TEX_UV] = uvs
	var m := ArrayMesh.new()
	m.add_surface_from_arrays(Mesh.PRIMITIVE_TRIANGLES, arr)
	return m


func set_frame(r: Rect2, vps: Vector2) -> void:
	frame = r
	vp_size = vps
	zoom = _zoom_for(mag)
	_placed = []
	if w > 0:
		_place_camera()


func in_bounds(p: Vector2i) -> bool:
	return p.x >= 0 and p.y >= 0 and p.x < w and p.y < h


func height_at(x: int, y: int) -> int:
	return int(tiles[y * w + x]["height"])


func top_y(x: int, y: int) -> float:
	var liquid := str(tiles[y * w + x]["terrain"]) in ["Water", "Lava"]
	return (height_at(x, y) + 1) * LEVEL - (SUNK if liquid else 0.0)


func tile_top(p: Vector2i) -> Vector3:
	return Vector3(p.x + 0.5, top_y(p.x, p.y), p.y + 0.5)


## Un numero da 0 a 99 che dipende solo dalla casella, senza file regolari.
func _tile_hash(x: int, y: int, salt: int) -> int:
	return hash(Vector3i(x, y, salt)) % 100


func _grow_plants() -> void:
	for c in _decor.get_children():
		c.queue_free()
	_plants.clear()
	_plants_key = 0
	for y in h:
		for x in w:
			_decorate(x, y, str(tiles[y * w + x]["terrain"]))


func _decorate(x: int, y: int, terrain: String) -> void:
	var side := 0.27 if _tile_hash(x, y, 1) < 50 else 0.73
	var deep := 0.25 + _tile_hash(x, y, 5) * 0.005
	var roll := _tile_hash(x, y, 2)
	match terrain:
		"Thicket":
			# Il sottobosco c'è sempre, basso: dice «boscaglia» senza coprire.
			# Gli alberi sono uno ogni tre caselle circa.
			_plant(x, y, "bush", Vector2(side, 0.72))
			if roll < 36:
				_plant(x, y, "tree", Vector2(1.0 - side, 0.3))
			elif roll < 60:
				_plant(x, y, "bush", Vector2(1.0 - side, 0.28), 3)
		"Stone":
			if roll < 15:
				_plant(x, y, "rock", Vector2(side, deep))
		"Grass":
			if roll < 20:
				_plant(x, y, "plant", Vector2(side, deep))
			elif roll < 23:
				_plant(x, y, "rock", Vector2(side, deep))
		"Sand":
			if roll < 5:
				_plant(x, y, "plant", Vector2(side, deep))
			elif roll < 8:
				_plant(x, y, "rock", Vector2(side, deep))


func _plant(x: int, y: int, kind: String, at: Vector2, salt := 0) -> void:
	var list: Array = _decor_rects.get(_biome + "/" + kind, [])
	if list.is_empty():
		return
	var c: Array = list[_tile_hash(x, y, 7 + salt) % list.size()]
	var s := _sprite(DECOR_TEX, Rect2(c[0], c[1], c[2], c[3]))
	s.flip_h = false  # la luce viene sempre da sinistra
	_decor.add_child(s)
	_plants.append({"sprite": s, "tile": Vector2i(x, y), "foot": Vector3(x + at.x, top_y(x, y), y + at.y),
		"size": Vector2(c[2], c[3]), "alpha": 1.0, "goal": 1.0})


## Riappoggia decorazioni e sprite ai pixel quando cambia l'inquadratura.
func _settle() -> void:
	var now := [yaw, pitch, zoom, pan, vp_size]
	if now == _placed:
		return
	_placed = now
	for d in _plants:
		var s: Sprite3D = d["sprite"]
		s.scale.y = _stretch()
		s.position = _stand(d["foot"], (d["size"] as Vector2).y)


## Le decorazioni che coprono un'unità, un oggetto a terra, una casella
## evidenziata o quella sotto il cursore diventano quasi trasparenti.
func _fade_plants(delta: float) -> void:
	# Si ricalcola solo quando cambia qualcosa che conta.
	var spots := []
	for i in _nodes:
		if (_nodes[i]["sprite"] as Node3D).visible:
			spots.append((_nodes[i]["pos"] as Vector3).snapped(Vector3.ONE * 0.1))
	var key := hash([spots, highlight.keys(), area.keys(), hover, loot.size(), snappedf(yaw, 1.0), snappedf(pitch, 1.0)])
	if key != _plants_key:
		_plants_key = key
		_choose_ghosts(spots)
	for d in _plants:
		if is_equal_approx(d["alpha"], d["goal"]):
			continue
		d["alpha"] = move_toward(d["alpha"], d["goal"], delta * 4.0)
		var s: Sprite3D = d["sprite"]
		var solid: bool = d["alpha"] > 0.99
		s.alpha_cut = SpriteBase3D.ALPHA_CUT_DISCARD if solid else SpriteBase3D.ALPHA_CUT_DISABLED
		s.modulate.a = d["alpha"]


## Il confronto è sullo schermo: `v` porta un punto nel piano della telecamera
## (x a destra, y in alto, z verso chi guarda).
func _choose_ghosts(spots: Array) -> void:
	var v := cam.global_transform.affine_inverse()
	var bodies := []
	for p in spots:
		var f: Vector3 = v * (p as Vector3)
		bodies.append([Rect2(f.x - 9 * PX, f.y, 18 * PX, 27 * PX), f.z])
	var marks := {}
	for group in [highlight, area]:
		for p in group:
			marks[p] = true
	if in_bounds(hover):
		marks[hover] = true
	for d in loot:
		marks[Vector2i(int(d["pos"]["x"]), int(d["pos"]["y"]))] = true
	for d in _plants:
		var f: Vector3 = v * (d["foot"] as Vector3)
		var sz: Vector2 = d["size"] * PX
		var r := Rect2(f.x - sz.x * 0.45, f.y, sz.x * 0.9, sz.y)
		var hides := false
		for b in bodies:
			if f.z > float(b[1]) - 0.25 and r.intersects(b[0]):
				hides = true
				break
		if not hides and not marks.is_empty():
			# Un albero copre al massimo le tre caselle dietro.
			var t: Vector2i = d["tile"]
			for dy in range(-3, 4):
				for dx in range(-3, 4):
					var q := t + Vector2i(dx, dy)
					if not marks.has(q):
						continue
					var c: Vector3 = v * tile_top(q)
					# Il rombo della casella, un po' ristretto.
					if q == t or (f.z > c.z and r.intersects(Rect2(c.x - 12 * PX, c.y - 5 * PX, 24 * PX, 10 * PX))):
						hides = true
		d["goal"] = GHOST if hides else 1.0


# ------------------------------------------------------------------ telecamera

func center() -> Vector3:
	var maxh := 0
	for t in tiles:
		maxh = maxi(maxh, int(t["height"]))
	return Vector3(w / 2.0, maxh * LEVEL * 0.5, h / 2.0)


func _place_camera() -> void:
	if cam == null:
		return
	var yr := deg_to_rad(yaw)
	var pr := deg_to_rad(pitch)
	var dir := Vector3(cos(pr) * sin(yr), sin(pr), cos(pr) * cos(yr))
	var target := center() + pan
	cam.position = target + dir * 60.0
	cam.look_at(target, Vector3.UP)
	cam.size = zoom
	# Il centro della mappa cade al centro dello spazio libero, non della finestra.
	if frame.size.x > 0.0 and vp_size.y > 0.0:
		var off := frame.get_center() - vp_size / 2.0
		var unit := zoom / vp_size.y
		cam.h_offset = -off.x * unit
		cam.v_offset = off.y * unit
	# L'origine del mondo cade su un pixel intero: con le proporzioni 2:1 ci
	# cadono anche tutti gli angoli delle caselle.
	if vp_size.y > 0.0:
		var o := cam.unproject_position(Vector3.ZERO)
		var f := (o - o.round()) * zoom / vp_size.y
		cam.h_offset += f.x
		cam.v_offset -= f.y


## Rotazione: a scatti di 90° fra le quattro viste isometriche (tasti e
## pulsanti) oppure libera durante il trascinamento, che al rilascio torna
## alla vista isometrica più vicina (`snap_iso`).
func rotate_by(deg: float, smooth := true) -> void:
	yaw_target += deg
	if not smooth:
		yaw = yaw_target


## Riporta la rotazione sulla vista isometrica più vicina (45° + multipli di 90°).
func snap_iso() -> void:
	yaw_target = round((yaw_target - 45.0) / 90.0) * 90.0 + 45.0


func tilt_by(deg: float) -> void:
	pitch = clampf(pitch + deg, PITCH_MIN, PITCH_MAX)


func zoom_by(steps: float) -> void:
	mag = clampi(mag + signi(int(steps)), 1, MAG_MAX)


func pan_by(screen_delta: Vector2) -> void:
	var right := cam.global_transform.basis.x
	var fwd := -cam.global_transform.basis.z
	right.y = 0
	fwd.y = 0
	var k := zoom / maxf(1.0, vp_size.y)
	pan += (-right.normalized() * screen_delta.x + fwd.normalized() * screen_delta.y) * k
	pan.x = clampf(pan.x, -w * 0.6, w * 0.6)
	pan.z = clampf(pan.z, -h * 0.6, h * 0.6)


func reset_view() -> void:
	yaw_target = 45.0
	pitch = ISO
	mag = 1
	pan = Vector3.ZERO


# ------------------------------------------------------------------ selezione

## Casella sotto il punto (coordinate della SubViewport), con raggio contro le colonne.
func pick(vp_pos: Vector2) -> Vector2i:
	if cam == null or w == 0:
		return Vector2i(-1, -1)
	var o := cam.project_ray_origin(vp_pos)
	var n := cam.project_ray_normal(vp_pos)
	var best := INF
	var hit := Vector2i(-1, -1)
	for y in h:
		for x in w:
			var t := _ray_box(o, n, Vector3(x, 0, y), Vector3(x + 1, top_y(x, y), y + 1))
			if t < best:
				best = t
				hit = Vector2i(x, y)
	return hit


func _ray_box(o: Vector3, n: Vector3, lo: Vector3, hi: Vector3) -> float:
	var tmin := -INF
	var tmax := INF
	for a in 3:
		if absf(n[a]) < 1e-9:
			if o[a] < lo[a] or o[a] > hi[a]:
				return INF
			continue
		var t1 := (lo[a] - o[a]) / n[a]
		var t2 := (hi[a] - o[a]) / n[a]
		tmin = maxf(tmin, minf(t1, t2))
		tmax = minf(tmax, maxf(t1, t2))
	if tmax < maxf(tmin, 0.0):
		return INF
	return tmin


func screen_of(world: Vector3) -> Vector2:
	return cam.unproject_position(world)


# ------------------------------------------------------------------ unità

func _sync_units() -> void:
	if not is_inside_tree() or tiles.is_empty():
		return
	var seen := {}
	for u in units:
		var i := int(u["index"])
		var visible_unit := bool(u["active"]) or str(u["condition"]) == "Defeated"
		seen[i] = true
		if not _nodes.has(i):
			var s := _sprite(Sprites.atlas(), Rect2(0, 0, 32, 32))
			# Sagoma che traspare quando il rilievo copre l'unità: si disegna
			# prima, senza profondità, e lo sprite vero la ricopre dove si vede.
			s.alpha_cut = SpriteBase3D.ALPHA_CUT_DISABLED
			s.render_priority = 3
			var g := _sprite(Sprites.atlas(), Rect2(0, 0, 32, 32))
			g.alpha_cut = SpriteBase3D.ALPHA_CUT_DISABLED
			g.no_depth_test = true
			g.render_priority = 2
			var tint: Color = UI.TEAM_COLORS[int(u["team"])]
			g.modulate = Color(tint.r, tint.g, tint.b, 0.5)
			add_child(g)
			add_child(s)
			var start := tile_top(Vector2i(int(u["x"]), int(u["y"])))
			_nodes[i] = {"sprite": s, "ghost": g, "pos": start}
		var node: Dictionary = _nodes[i]
		var tile := Vector2i(int(u["x"]), int(u["y"]))
		if node.has("tile") and node["tile"] != tile and bool(u["active"]):
			# Nuova casella: si cammina lungo il percorso, casella per casella.
			var jump := int(u["stats"]["jump"]) if u.has("stats") else 3
			var waypoints: Array = []
			for p in _grid_path(node["tile"], tile, jump):
				waypoints.append(tile_top(p))
			node["path"] = waypoints
			node["seg_from"] = node["pos"]
			node["seg_t"] = 0.0
		node["tile"] = tile
		node["target"] = tile_top(tile)
		node["unit"] = u
		(node["sprite"] as Sprite3D).visible = visible_unit
		(node["ghost"] as Sprite3D).visible = visible_unit and bool(u["active"])
	for i in _nodes.keys():
		if not seen.has(i):
			(_nodes[i]["sprite"] as Node).queue_free()
			(_nodes[i]["ghost"] as Node).queue_free()
			_nodes.erase(i)


# ------------------------------------------------------------------ bottino a terra

func _sync_loot() -> void:
	for n in _loot_nodes:
		(n as Node).queue_free()
	_loot_nodes.clear()
	if not is_inside_tree() or tiles.is_empty():
		return
	var per_tile := {}
	for d in loot:
		var p := Vector2i(int(d["pos"]["x"]), int(d["pos"]["y"]))
		var k: int = per_tile.get(p, 0)
		per_tile[p] = k + 1
		var rarity := str(Items.info(str(d["item"])).get("rarity", "common"))
		var s := Sprite3D.new()
		var bag := Items.icon("bag")
		s.texture = bag if bag != null else Items.bag_texture(rarity)
		s.pixel_size = PX
		s.scale.y = _stretch()
		s.billboard = BaseMaterial3D.BILLBOARD_FIXED_Y
		s.shaded = false
		s.texture_filter = BaseMaterial3D.TEXTURE_FILTER_NEAREST
		s.alpha_cut = SpriteBase3D.ALPHA_CUT_DISCARD
		# Più oggetti sulla stessa casella si dispongono a ventaglio.
		var off := Vector3(0.18 * k - 0.1, 0.0, 0.12 * k)
		s.set_meta("base", tile_top(p) + off)
		s.set_meta("phase", float(p.x * 7 + p.y * 3 + k))
		s.set_meta("glow", rarity in ["epic", "legendary", "mythic"])
		s.set_meta("rank", maxi(0, Items.RARITY_ORDER.find(rarity)))
		s.position = tile_top(p)
		# Scintilla del colore della rarità sopra il sacchetto.
		var sp := Sprite3D.new()
		sp.texture = Items.spark_texture(rarity)
		sp.pixel_size = PX
		sp.billboard = BaseMaterial3D.BILLBOARD_ENABLED
		sp.shaded = false
		sp.texture_filter = BaseMaterial3D.TEXTURE_FILTER_NEAREST
		sp.alpha_cut = SpriteBase3D.ALPHA_CUT_DISCARD
		sp.position = Vector3(0.12, 0.42, 0)
		s.add_child(sp)
		add_child(s)
		_loot_nodes.append(s)


func _animate_loot() -> void:
	for s in _loot_nodes:
		var sp := s as Sprite3D
		var ph: float = sp.get_meta("phase")
		sp.scale.y = _stretch()
		sp.position = _stand(sp.get_meta("base"), 36.0 + roundf(sin(time * 3.0 + ph)) * 2.0)
		if bool(sp.get_meta("glow")):
			var g := 1.0 + 0.35 * (0.5 + 0.5 * sin(time * 5.0 + ph))
			sp.modulate = Color(g, g, g)


# ------------------------------------------------------------------ campi

func _sync_fields() -> void:
	for n in _field_nodes:
		(n["sprite"] as Node).queue_free()
	_field_nodes.clear()
	if not is_inside_tree() or tiles.is_empty():
		return
	for f in fields:
		var p := Vector2i(int(f["pos"]["x"]), int(f["pos"]["y"]))
		var row := FIELD_ORDER.find(str(f["kind"]))
		if row < 0 or not in_bounds(p):
			continue
		var s := _sprite(_field_tex, Rect2(_field_frames * 32, row * 40, 32, 40))
		s.alpha_cut = SpriteBase3D.ALPHA_CUT_DISCARD
		s.render_priority = 4
		add_child(s)
		_field_nodes.append({"sprite": s, "row": row, "tile": p, "phase": _tile_hash(p.x, p.y, 3) % _field_frames})


## Il suolo dei campi sul terreno e, in piedi, fiamme, bruma e rovi.
func _draw_fields() -> void:
	_field_mesh.clear_surfaces()
	if _field_nodes.is_empty():
		return
	var turn := deg_to_rad(maxi(0, _view_q) * 90.0)
	var sz := Vector2(_field_tex.get_size())
	_field_mesh.surface_begin(Mesh.PRIMITIVE_TRIANGLES)
	for n in _field_nodes:
		var f: int = (int(time * 9.0) + int(n["phase"])) % _field_frames
		var row: int = n["row"]
		var at := tile_top(n["tile"]) + Vector3(0, 0.012, 0)
		var pts := []
		for c in [Vector3(-0.5, 0, -0.5), Vector3(0.5, 0, -0.5), Vector3(0.5, 0, 0.5), Vector3(-0.5, 0, 0.5)]:
			pts.append(at + (c as Vector3).rotated(Vector3.UP, turn))
		var o := Vector2(f * 32, row * 40 + 24)
		var uv := [o + Vector2(16, 0), o + Vector2(32, 8), o + Vector2(16, 16), o + Vector2(0, 8)]
		for i in [0, 1, 2, 0, 2, 3]:
			_field_mesh.surface_set_uv(uv[i] / sz)
			_field_mesh.surface_add_vertex(pts[i])
		var s: Sprite3D = n["sprite"]
		s.region_rect = Rect2((_field_frames + f) * 32, row * 40, 32, 40)
		s.scale.y = _stretch()
		# Il disegno arriva otto pixel sotto il centro della casella: si porta
		# avanti di altrettanto, così copre i piedi di chi ci sta dentro.
		var toward := cam.global_transform.basis.z
		toward.y = 0.0
		s.position = _stand(tile_top(n["tile"]) + toward.normalized() * 0.5, 40.0)
	_field_mesh.surface_end()


# ------------------------------------------------------------------ effetti

## Punto del mondo sulla tela degli effetti (che ha i pixel della scena, non
## dello schermo ingrandito).
func _fx_at(world: Vector3) -> Vector2:
	return screen_of(world) / mag


func _feet(unit: int) -> Vector2:
	return _fx_at(_nodes[unit]["pos"] as Vector3) if _nodes.has(unit) else Vector2.ZERO


## Abilità in scena: cerchio, proiettile ed effetto sull'area. Restituisce i
## secondi fino al colpo.
func cast(user: int, ability: String, target: Vector2i, aoe: int, delay := 0.0) -> float:
	var at := PackedVector2Array([_fx_at(tile_top(target))])
	for d in range(1, aoe + 1):
		for y in range(target.y - d, target.y + d + 1):
			for x in range(target.x - d, target.x + d + 1):
				var p := Vector2i(x, y)
				if absi(p.x - target.x) + absi(p.y - target.y) == d and in_bounds(p):
					at.append(_fx_at(tile_top(p)))
	return fx.cast(ability, _feet(user), at, delay)


## Effetto singolo su una casella (vedi `TacticaFx.effect`).
func effect(name: String, hue: String, tile: Vector2i, tier := 1, delay := 0.0) -> void:
	if in_bounds(tile):
		fx.effect(name, hue, tier, _fx_at(tile_top(tile)), delay)


func status_effect(variant: String, tile: Vector2i, delay := 0.0) -> void:
	if in_bounds(tile):
		fx.status(variant, _fx_at(tile_top(tile)), delay)


func combo_effect(variant: String, tile: Vector2i, delay := 0.0) -> void:
	if in_bounds(tile):
		fx.combo(variant, _fx_at(tile_top(tile)), delay)


func _update_fx(delta: float) -> void:
	if _fx_mag != mag:
		_fx_mag = mag
		_fx_origin = Vector2.INF
	fx.resize(maxi(1, ceili(vp_size.x / mag)), maxi(1, ceili(vp_size.y / mag)))
	# Se la telecamera si muove, quel che è in corso la segue.
	var o := _fx_at(Vector3.ZERO)
	if _fx_origin != Vector2.INF and o.distance_to(_fx_origin) > 0.01:
		fx.shift(o - _fx_origin)
	_fx_origin = o
	_aura_t -= delta
	if _aura_t <= 0.0:
		_aura_t = 0.1
		var list := []
		for i in _nodes:
			var u: Dictionary = _nodes[i]["unit"]
			if bool(u["active"]):
				for st in u.get("statuses", []):
					list.append([str(st["key"]), _feet(i)])
		for s in _loot_nodes:
			list.append(["loot%d" % int((s as Node).get_meta("rank")), _fx_at((s as Node).get_meta("base"))])
		fx.set_auras(list)
	fx.step(delta)


## Percorso a passi di una casella (BFS sull'altezza superabile); se non c'è, salto diretto.
func _grid_path(a: Vector2i, b: Vector2i, jump: int) -> Array[Vector2i]:
	var prev := {a: a}
	var queue: Array[Vector2i] = [a]
	while not queue.is_empty():
		var p: Vector2i = queue.pop_front()
		if p == b:
			break
		for d in [Vector2i(1, 0), Vector2i(-1, 0), Vector2i(0, 1), Vector2i(0, -1)]:
			var n: Vector2i = p + d
			if in_bounds(n) and not prev.has(n) and absi(height_at(n.x, n.y) - height_at(p.x, p.y)) <= jump:
				prev[n] = p
				queue.append(n)
	if not prev.has(b):
		return [b]
	var out: Array[Vector2i] = []
	var c := b
	while c != a:
		out.push_front(c)
		c = prev[c]
	return out


## Slancio di chi agisce: `lunge` (affondo verso la casella e ritorno), `leap`
## (balzo fin lì e ritorno), `recoil` (contraccolpo di chi è colpito).
func gesture(unit: int, kind: String, toward: Vector2i, delay := 0.0) -> void:
	if not _nodes.has(unit) or not in_bounds(toward):
		return
	var d: Vector3 = tile_top(toward) - (_nodes[unit]["pos"] as Vector3)
	var dur: float = {"lunge": 0.34, "leap": 0.75, "recoil": 0.22}.get(kind, 0.3)
	_nodes[unit]["gesture"] = {"kind": kind, "d": d, "t": -delay, "dur": dur}


func _gesture_offset(node: Dictionary, delta: float) -> Vector3:
	if not node.has("gesture"):
		return Vector3.ZERO
	var g: Dictionary = node["gesture"]
	g["t"] += delta
	var k: float = float(g["t"]) / float(g["dur"])
	if k < 0.0:
		return Vector3.ZERO
	if k >= 1.0:
		node.erase("gesture")
		return Vector3.ZERO
	var d: Vector3 = g["d"]
	var flat := Vector3(d.x, 0, d.z)
	match str(g["kind"]):
		"leap":
			# Sale, piomba sul bersaglio a metà e torna indietro.
			var there := clampf(k * 2.0, 0.0, 1.0) if k < 0.5 else 1.0 - clampf((k - 0.55) / 0.45, 0.0, 1.0)
			var up := sin(PI * clampf(k * 2.0, 0.0, 1.0)) * 2.4 if k < 0.5 else sin(PI * clampf((k - 0.5) * 2.0, 0.0, 1.0)) * 0.9
			return d * there * 0.8 + Vector3(0, up, 0)
		"recoil":
			return -flat.normalized() * sin(PI * k) * 0.16
	# Affondo: piccola rincorsa, scatto, ritorno.
	var push := -0.14 * sin(PI * k / 0.3) if k < 0.3 else sin(PI * (k - 0.3) / 0.7) * 0.5
	return flat.normalized() * push


## Lampo bianco sull'unità colpita.
func flash(unit: int, delay := 0.0) -> void:
	if _nodes.has(unit):
		_nodes[unit]["flash"] = time + delay


## La barra degli HP scende quando il colpo arriva, non prima.
func hold_hp(unit: int, hp: int, delay: float) -> void:
	if _nodes.has(unit):
		var q: Array = _nodes[unit].get("hp_queue", [])
		q.append([time + delay, hp])
		_nodes[unit]["hp_queue"] = q


## Chi si muove aspetta (una spinta arriva quando arriva il colpo). `slide`:
## scivola dritto invece di camminare.
func hold_move(unit: int, delay: float, slide := false) -> void:
	if not _nodes.has(unit):
		return
	_nodes[unit]["wait"] = time + delay
	if slide:
		_nodes[unit]["path"] = []


## Chi va KO cade quando il colpo arriva.
func hold_ko(unit: int, delay: float) -> void:
	if _nodes.has(unit):
		_nodes[unit]["ko_at"] = time + delay


## Secondi che servono all'unità per arrivare in fondo al percorso.
func walk_time(unit: int) -> float:
	return (_nodes[unit].get("path", []) as Array).size() / WALK if _nodes.has(unit) else 0.0


func say(unit: int, text: String, delay := 0.0, secs := 2.6) -> void:
	bubbles = bubbles.filter(func(b: Dictionary) -> bool: return int(b["unit"]) != unit)
	bubbles.append({"unit": unit, "text": text, "t": -delay, "until": secs})


func play(unit: int, kind: String, duration := 0.45) -> void:
	if not anim.has(unit):
		anim[unit] = {}
	anim[unit][kind] = time + duration


func _anim_on(unit: int, kind: String) -> bool:
	return anim.has(unit) and anim[unit].get(kind, 0.0) > time


func add_float(p: Vector2i, text: String, color: Color, delay := 0.0, big := false) -> void:
	if not in_bounds(p):
		return
	floats.append({"tile": p, "world": tile_top(p) + Vector3(0, 1.9, 0), "text": text, "color": color,
		"t": -delay, "big": big})


func _process(delta: float) -> void:
	time += delta
	_animate_loot()
	yaw = lerpf(yaw, yaw_target, minf(1.0, delta * 10.0))
	if absf(yaw - yaw_target) < 0.05:
		yaw = yaw_target
	var goal := _zoom_for(mag)
	zoom = lerpf(zoom, goal, minf(1.0, delta * 12.0))
	if absf(zoom - goal) < 0.02:
		zoom = goal
	_show_view()
	_place_camera()
	_settle()
	var right := cam.global_transform.basis.x
	var toward := cam.global_transform.basis.z
	right.y = 0
	toward.y = 0
	for i in _nodes:
		var node: Dictionary = _nodes[i]
		var u: Dictionary = node["unit"]
		var target: Vector3 = node["target"]
		var pos: Vector3 = node["pos"]
		var walking := false
		var walk_dir := Vector3.ZERO
		var path: Array = node.get("path", [])
		if time < float(node.get("wait", -1.0)):
			pass
		elif not path.is_empty():
			walking = true
			var from: Vector3 = node["seg_from"]
			var to: Vector3 = path[0]
			walk_dir = Vector3(to.x - from.x, 0, to.z - from.z).normalized()
			var t: float = float(node["seg_t"]) + delta * WALK
			if t >= 1.0:
				pos = to
				path.pop_front()
				node["seg_from"] = to
				node["seg_t"] = 0.0
			else:
				pos = from.lerp(to, t)
				# Piccolo salto, più alto se si cambia livello.
				pos.y = lerpf(from.y, to.y, t) + sin(PI * t) * (0.12 + 0.6 * absf(to.y - from.y))
				node["seg_t"] = t
		else:
			pos = pos.move_toward(target, delta * 9.0)
		node["pos"] = pos
		var off := _gesture_offset(node, delta)
		var s: Sprite3D = node["sprite"]
		var ko := str(u["condition"]) == "Defeated" and time >= float(node.get("ko_at", -1.0))
		var d: Vector3 = walk_dir if walking else DIR_VEC.get(str(u["facing"]), Vector3(1, 0, 0))
		var front := d.dot(toward) >= 0.0
		var frame: String
		if ko:
			frame = "ko"
		elif _anim_on(i, "act"):
			frame = "front_act" if front else "back_act"
		elif walking:
			frame = ("front_walk" if front else "back_walk") + str(int(time * 8.0) % 2)
		else:
			frame = ("front_idle" if front else "back_idle") + str(int(time * 2.2 + i * 0.37) % 2)
		s.region_rect = Sprites.region(str(u["class"]), int(u["team"]), str(u["name"]), frame, str(u.get("people", "human")))
		s.flip_h = (not ko) and d.dot(right) < 0.0
		var shake := Vector3.ZERO
		if _anim_on(i, "hurt"):
			shake = right.normalized() * (PX if int(time * 30) % 2 == 0 else -PX)
			s.modulate = Color(1, 0.45, 0.45)
		else:
			s.modulate = Color(1, 1, 1, 0.7 if ko else 1.0)
		var lit: float = time - float(node.get("flash", -9.0))
		if lit >= 0.0 and lit < 0.12:
			s.modulate = Color(6, 6, 6)
		elif not ko and _has_status(u, "frozen"):
			s.modulate = Color(0.6, 0.85, 1.3)
		elif not ko and _has_status(u, "shadow"):
			s.modulate = Color(0.5, 0.45, 0.8, 0.75)
		if not ko and _has_status(u, "flight"):
			off.y += 0.35 + 0.08 * sin(time * 3.0 + i)
		s.scale.y = _stretch()
		# Due pixel vuoti sotto i piedi nel disegno.
		s.position = _stand(pos + off, 28.0) + shake
		var g: Sprite3D = node["ghost"]
		g.region_rect = s.region_rect
		g.flip_h = s.flip_h
		g.scale = s.scale
		g.position = s.position
	if active >= 0 and _nodes.has(active) and bool(_nodes[active]["unit"]["active"]):
		_arrow.visible = true
		_arrow.scale.y = _stretch()
		_arrow.position = _stand(_nodes[active]["pos"], 92.0 + roundf(sin(time * 4.0) * 1.5) * 2.0)
	else:
		_arrow.visible = false
	for f in floats:
		f["t"] += delta
	floats = floats.filter(func(f: Dictionary) -> bool: return f["t"] < 1.4)
	for b in bubbles:
		b["t"] += delta
	bubbles = bubbles.filter(func(b: Dictionary) -> bool: return b["t"] < b["until"])
	_draw_fields()
	_update_fx(delta)
	_fade_plants(delta)
	_draw_overlay()


func _has_status(u: Dictionary, key: String) -> bool:
	for st in u.get("statuses", []):
		if str(st["key"]) == key:
			return true
	return false


## HP da mostrare adesso: quelli veri, salvo colpi ancora in volo.
func _shown_hp(node: Dictionary) -> int:
	var hp := int(node["unit"]["hp"])
	var q: Array = node.get("hp_queue", [])
	if q.is_empty():
		node["hp_seen"] = hp
		return hp
	while not q.is_empty() and time >= float(q[0][0]):
		node["hp_seen"] = int(q[0][1])
		q.pop_front()
	return int(node.get("hp_seen", hp))


func _draw_overlay() -> void:
	_overlay_mesh.clear_surfaces()
	if w == 0:
		return
	_overlay_mesh.surface_begin(Mesh.PRIMITIVE_TRIANGLES)
	# Caselle evidenziate: riempimento che pulsa piano e bordo luminoso.
	var pulse := 0.88 + 0.12 * sin(time * 4.0)
	for p in highlight:
		var col: Color = highlight[p]
		_mark(tile_top(p), 0, Color(col.r, col.g, col.b, pulse), 0.015)
	for p in area:
		_mark(tile_top(p), 1, Color(1, 0.66, 0.2, 1.0), 0.02)
	for i in _nodes:
		var u: Dictionary = _nodes[i]["unit"]
		if not bool(u["active"]):
			continue
		_mark(_nodes[i]["pos"], 3, Color.WHITE, 0.025)
		var ring: Color = UI.TEAM_COLORS[int(u["team"])]
		if i == active:
			ring = ring.lerp(UI.ACCENT, 0.5 + 0.5 * sin(time * 5.0))
		_mark(_nodes[i]["pos"], 4, ring.lightened(0.15), 0.03)
	if in_bounds(hover):
		_mark(tile_top(hover), 2, Color(1, 0.95, 0.7, 0.8 + 0.2 * sin(time * 6.0)), 0.035)
	_mark(Vector3.ZERO, 0, Color(0, 0, 0, 0), 0.0)
	_overlay_mesh.surface_end()


## Un segno della striscia `_marks_texture` steso sul terreno, col centro in `at`.
func _mark(at: Vector3, cell: int, col: Color, lift: float) -> void:
	# Angoli del rombo sullo schermo: alto, destra, basso, sinistra.
	var turn := deg_to_rad(maxi(0, _view_q) * 90.0)
	var pts := []
	for c in [Vector3(-0.5, 0, -0.5), Vector3(0.5, 0, -0.5), Vector3(0.5, 0, 0.5), Vector3(-0.5, 0, 0.5)]:
		pts.append(at + (c as Vector3).rotated(Vector3.UP, turn) + Vector3(0, lift, 0))
	var uv := [Vector2(16, 0), Vector2(32, 8), Vector2(16, 16), Vector2(0, 8)]
	for i in [0, 1, 2, 0, 2, 3]:
		_overlay_mesh.surface_set_color(col)
		_overlay_mesh.surface_set_uv((uv[i] + Vector2(cell * 32, 0)) / Vector2(160, 16))
		_overlay_mesh.surface_add_vertex(pts[i])


## Disegna barre degli HP e numeri fluttuanti su un Control in coordinate di
## schermo (`scale` = fattore di ingrandimento della SubViewport).
func draw_hud(ci: CanvasItem, scale: float, font: Font) -> void:
	if cam == null:
		return
	for i in _nodes:
		var node: Dictionary = _nodes[i]
		var u: Dictionary = node["unit"]
		if not bool(u["active"]) and time >= float(node.get("ko_at", -1.0)):
			continue
		var head := screen_of((node["pos"] as Vector3) + Vector3(0, 1.75, 0)) * scale
		var ratio := clampf(float(_shown_hp(node)) / maxf(1.0, float(u["max_hp"])), 0.0, 1.0)
		# La parte appena persa resta chiara un momento, poi si accorcia.
		var trail := maxf(ratio, move_toward(float(node.get("trail", ratio)), ratio, 0.012))
		node["trail"] = trail
		var bw := 8.0 * scale
		var bar := Rect2(head + Vector2(-bw, 0), Vector2(bw * 2, scale * 2))
		ci.draw_rect(bar.grow(scale), Color(0.06, 0.04, 0.1))
		var hp_col := UI.GOOD if ratio > 0.5 else (UI.ACCENT if ratio > 0.25 else UI.BAD)
		if trail > ratio:
			ci.draw_rect(Rect2(bar.position, Vector2(roundf(bar.size.x * trail / scale) * scale, bar.size.y)), Color("fff2b8"))
		ci.draw_rect(Rect2(bar.position, Vector2(roundf(bar.size.x * ratio / scale) * scale, bar.size.y)), hp_col)
		var team_col: Color = UI.TEAM_COLORS[int(u["team"])]
		ci.draw_rect(Rect2(bar.position + Vector2(-scale * 3, -scale), Vector2(scale * 2, scale * 4)), team_col)
		if int(u["suspended"]) > 0:
			ci.draw_rect(Rect2(bar.end + Vector2(scale * 2, -scale * 3), Vector2(scale * 3, scale * 3)), UI.ACCENT)
		# Icone degli status sopra la barra, al massimo quattro per riga.
		var n := 0
		for st in u.get("statuses", []):
			var ic := Items.status_icon(str(st["key"]))
			var at := Vector2(bar.position.x - 2 + (n % 4) * 8, bar.position.y - 10 - (n / 4) * 8) * 1.0
			if ic != null:
				ci.draw_texture(ic, at)
			else:
				ci.draw_rect(Rect2(at, Vector2(5, 5)), STATUS_COLORS.get(str(st["key"]), Color.WHITE))
			n += 1
		if i == champion or bool(u.get("elite", false)):
			# Corona a pixel sopra il campione.
			var c := head + Vector2(0, -scale * (5 if n == 0 else 14))
			var s := scale
			for r in [Rect2(-3, 0, 7, 2), Rect2(-3, -2, 1, 2), Rect2(0, -3, 1, 3), Rect2(3, -2, 1, 2)]:
				ci.draw_rect(Rect2(c + r.position * s, r.size * s), UI.ACCENT)
			ci.draw_rect(Rect2(c + Vector2(0, 0.5) * s, Vector2(s, s)), UI.BAD)
	# Scritte che salgono: contorno di un pixel, impilate senza accavallarsi.
	var taken: Array[Rect2] = []
	for f in floats:
		var t: float = f["t"]
		if t < 0.0:
			continue
		# I critici sono scritti al doppio, con un rimbalzo.
		var fs := UI.FONT_L if bool(f.get("big", false)) else UI.FONT_M
		var tall := fs
		var wide := font.get_string_size(f["text"], HORIZONTAL_ALIGNMENT_LEFT, -1, fs).x
		var hop := -10.0 * absf(sin(minf(t, 0.45) * 7.0)) if t < 0.45 else 0.0
		var at := (screen_of(f["world"]) * scale + Vector2(-wide / 2.0, -22.0 * minf(t, 1.0) + hop)).round()
		var box := Rect2(at - Vector2(1, tall - 3), Vector2(wide + 2, tall))
		for r in taken:
			if r.intersects(box):
				at.y += r.position.y - tall - box.position.y
				box.position.y = r.position.y - tall
		taken.append(box)
		# Niente dissolvenza: con 256 colori sporcherebbe, si spegne a scatti.
		if t > 1.15 and int(t * 20.0) % 2 == 0:
			continue
		for o in [Vector2(-1, 0), Vector2(1, 0), Vector2(0, -1), Vector2(0, 1), Vector2(1, 1)]:
			ci.draw_string(font, at + o * (2 if fs == UI.FONT_L else 1), f["text"], HORIZONTAL_ALIGNMENT_LEFT, -1, fs, Color("0b0a1a"))
		ci.draw_string(font, at, f["text"], HORIZONTAL_ALIGNMENT_LEFT, -1, fs, f["color"])
	_draw_bubbles(ci, scale)


## Fumetti a pixel sopra le unità che parlano.
func _draw_bubbles(ci: CanvasItem, scale: float) -> void:
	var font := UI.small_font()
	for b in bubbles:
		var i: int = b["unit"]
		if float(b["t"]) < 0.0 or not _nodes.has(i):
			continue
		var lines := _wrap(str(b["text"]), font, 150.0)
		var wide := 0.0
		for l in lines:
			wide = maxf(wide, font.get_string_size(l, HORIZONTAL_ALIGNMENT_LEFT, -1, UI.FONT_S).x)
		var sz := Vector2(ceilf(wide) + 12, lines.size() * 13 + 7)
		var head := (screen_of((_nodes[i]["pos"] as Vector3) + Vector3(0, 1.95, 0)) * scale).round()
		var at := head + Vector2(-roundf(sz.x * 0.35), -sz.y - 8)
		at.x = clampf(at.x, frame.position.x + 3, maxf(frame.position.x + 3, frame.end.x - sz.x - 3))
		at.y = maxf(at.y, frame.position.y + 3)
		var paper := Color("fff6dc")
		var ink := Color("2a1a3a")
		# Bordo scuro ad angoli smussati, carta chiara, ombra di sotto.
		ci.draw_rect(Rect2(at + Vector2(1, 0), sz - Vector2(2, 0)), ink)
		ci.draw_rect(Rect2(at + Vector2(0, 1), sz - Vector2(0, 2)), ink)
		ci.draw_rect(Rect2(at + Vector2(1, 1), sz - Vector2(2, 2)), paper)
		ci.draw_rect(Rect2(at + Vector2(2, sz.y - 3), Vector2(sz.x - 4, 2)), Color("e0c890"))
		for k in 5:
			var y := at.y + sz.y - 1 + k
			ci.draw_rect(Rect2(clampf(head.x, at.x + 6, at.x + sz.x - 12) + k * 0.5 - 1, y, 7 - k, 1), ink)
			if k < 4:
				ci.draw_rect(Rect2(clampf(head.x, at.x + 6, at.x + sz.x - 12) + k * 0.5, y, 5 - k, 1), paper)
		for k in lines.size():
			ci.draw_string(font, at + Vector2(6, 13 + k * 13), lines[k], HORIZONTAL_ALIGNMENT_LEFT, -1, UI.FONT_S, ink)


static func _wrap(text: String, font: Font, width: float) -> Array[String]:
	var out: Array[String] = [""]
	for word in text.split(" "):
		var next := word if out[-1] == "" else out[-1] + " " + word
		if out[-1] != "" and font.get_string_size(next, HORIZONTAL_ALIGNMENT_LEFT, -1, UI.FONT_S).x > width:
			out.append(word)
		else:
			out[-1] = next
	return out
