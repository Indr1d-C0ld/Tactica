extends Control
## Quadro della schermata di accesso: un'isola di battaglia vera, dipinta dal
## motore, che cambia vista ogni tanto.

const Board3D := preload("res://scripts/board3d.gd")

var _board: Board3D
var _wait := 0.0


func _ready() -> void:
	mouse_filter = MOUSE_FILTER_IGNORE
	set_anchors_and_offsets_preset(PRESET_FULL_RECT)
	var a := TacticaEngine.demo_party_json(0, 3, 5)
	var b := TacticaEngine.demo_party_json(1, 3, 5)
	var engine := TacticaEngine.new_local(randi(), a.substr(0, a.length() - 1) + "," + b.substr(1), 2)
	var back := TextureRect.new()
	back.mouse_filter = MOUSE_FILTER_IGNORE
	add_child(back)
	var vp := SubViewport.new()
	vp.transparent_bg = true
	vp.own_world_3d = true
	vp.size = Vector2i(960, 540)
	vp.render_target_update_mode = SubViewport.UPDATE_ALWAYS
	add_child(vp)
	_board = Board3D.new()
	vp.add_child(_board)
	var view := TextureRect.new()
	view.texture = vp.get_texture()
	view.mouse_filter = MOUSE_FILTER_IGNORE
	add_child(view)
	_board.painter = engine
	_board.units = JSON.parse_string(engine.units_view_json())
	_board.set_frame(Rect2(366, 24, 590, 500), Vector2(vp.size))
	_board.set_map(JSON.parse_string(engine.snapshot_json())["map"])
	back.texture = preload("res://scripts/art.gd").tex("backdrop_" + _board._biome)


func _process(delta: float) -> void:
	_wait += delta
	if _wait > 14.0:
		_wait = 0.0
		_board.rotate_by(90.0)
