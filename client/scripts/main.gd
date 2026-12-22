extends Control
## Gestione delle schermate e modalità automatica (per test e dimostrazioni).
##
## Argomenti dopo `--` (es. `godot --path client -- --autoplay --offline`):
##   --autoplay            gioca da solo con i suggerimenti dell'IA
##   --offline             schermaglia locale, senza server
##   --server=URL          indirizzo del server (predefinito http://127.0.0.1:7777)
##   --user=NOME --pass=PW credenziali (registra l'account se non esiste)
##   --mode=pve|pvp        modalità della partita automatica
##   --shots=CARTELLA      salva schermate PNG dei momenti salienti
##   --test-mouse          con --autoplay: prova passaggio e clic del mouse su una
##                         casella (esce con 0 se il gioco li vede, 1 altrimenti)
##   --test-panel          con --autoplay: chiude otto turni con clic veri sui
##                         pulsanti, anche col pannello pieno (0 se ci riesce)
##   --seed=N              con --offline: mappa e battaglia sempre uguali
##   --paced               con --autoplay: le scene durano quanto in una partita vera
##   --film=MS             con --shots e --paced: un fotogramma ogni MS millisecondi
##                         (al massimo 60), per rivedere effetti e animazioni
##   --test-view           con --autoplay --offline (serve lo schermo): misura quante
##                         caselle evidenziate e quanta parte delle unità si vedono
##   --test-reconnect      con --autoplay e un server: fa cadere la connessione a
##                         metà partita e controlla che si rientri

const UI := preload("res://scripts/ui.gd")
const LoginScreen := preload("res://scripts/login.gd")
const MenuScreen := preload("res://scripts/menu.gd")
const BattleScreen := preload("res://scripts/battle.gd")
const WorldScreen := preload("res://scripts/worldmap.gd")

var opts := {}
var current: Control = null


func _ready() -> void:
	# La radice contiene solo le schermate: non deve trattenere il mouse,
	# altrimenti i clic sulla mappa della battaglia non arrivano mai.
	mouse_filter = Control.MOUSE_FILTER_IGNORE
	_parse_args()
	theme = _make_theme()
	_add_palette()
	_setup_window()
	_read_default_server()
	if opts.has("server"):
		Net.base_url = str(opts["server"])
	if opts.get("offline", false):
		start_local_battle()
	elif opts.get("autoplay", false) and opts.has("user"):
		_autoplay_login()
	else:
		show_login()


const VIEW_CFG := "user://view.cfg"
var _full := false


## Il gioco è largo 960x540 pixel e si ingrandisce per numeri interi. Se sullo
## schermo ci sta il doppio solo a tutto schermo, si parte così; F11 cambia.
func _setup_window() -> void:
	if autoplay() or DisplayServer.get_name() == "headless":
		return
	var cfg := ConfigFile.new()
	var usable := DisplayServer.screen_get_usable_rect().size - Vector2i(8, 48)
	var whole := DisplayServer.screen_get_size()
	var fits := maxi(1, mini(usable.x / 960, usable.y / 540))
	var full := mini(whole.x / 960, whole.y / 540) > fits
	if cfg.load(VIEW_CFG) == OK:
		full = bool(cfg.get_value("view", "fullscreen", full))
	get_window().size_changed.connect(_choose_scaling)
	get_window().size = Vector2i(960, 540) * fits
	get_window().move_to_center()
	set_fullscreen(full, false)


func is_fullscreen() -> bool:
	return _full


func set_fullscreen(on: bool, remember := true) -> void:
	_full = on
	get_window().mode = Window.MODE_FULLSCREEN if on else Window.MODE_WINDOWED
	_choose_scaling()
	if remember:
		var cfg := ConfigFile.new()
		cfg.load(VIEW_CFG)
		cfg.set_value("view", "fullscreen", on)
		cfg.save(VIEW_CFG)


## Pixel tutti uguali se l'ingrandimento intero riempie quasi tutto lo schermo;
## altrimenti si riempie la finestra.
func _choose_scaling() -> void:
	var s := Vector2(get_window().size)
	var k := minf(s.x / 960.0, s.y / 540.0)
	get_window().content_scale_stretch = Window.CONTENT_SCALE_STRETCH_INTEGER if k >= 1.0 and floorf(k) / k >= 0.85 \
		else Window.CONTENT_SCALE_STRETCH_FRACTIONAL


func _input(event: InputEvent) -> void:
	if event is InputEventKey and event.pressed and not event.echo and event.keycode == KEY_F11:
		set_fullscreen(not _full)
		get_viewport().set_input_as_handled()


## Fondale di un ambiente, a tutto schermo e un po' spento dietro i menu.
static func backdrop(name: String, dim := 0.0) -> Control:
	var t := TextureRect.new()
	t.texture = preload("res://scripts/art.gd").tex("backdrop_" + name)
	t.mouse_filter = Control.MOUSE_FILTER_IGNORE
	t.modulate = Color(1.0 - dim, 1.0 - dim, 1.0 - dim * 0.7)
	UI.full_rect(t)
	return t


## Tutto lo schermo passa dalla palette di 256 colori del gioco.
func _add_palette() -> void:
	var layer := CanvasLayer.new()
	layer.layer = 120
	var r := ColorRect.new()
	r.mouse_filter = Control.MOUSE_FILTER_IGNORE
	var m := ShaderMaterial.new()
	m.shader = preload("res://shaders/palette.gdshader")
	m.set_shader_parameter("lut", load("res://assets/palette_lut.png"))
	r.material = m
	UI.full_rect(r)
	layer.add_child(r)
	add_child(layer)


## Cornici disegnate da tools/pixelart/frames.py: [margine del disegno,
## margine del contenuto ai lati, sopra e sotto].
const FRAMES := {"window": [12, 11, 10], "bar": [6, 9, 5], "button": [5, 8, 3], "button_hover": [5, 8, 3],
	"button_pressed": [5, 8, 3], "button_disabled": [5, 8, 3], "main": [5, 8, 3], "main_hover": [5, 8, 3],
	"field": [5, 8, 4], "slot": [3, 3, 3]}


func _make_theme() -> Theme:
	var t := Theme.new()
	# Font bitmap originali, ingranditi solo per multipli interi (pixel nitidi).
	t.default_font = UI.font("tactica15")
	t.default_font_size = UI.FONT_M
	t.set_stylebox("panel", "PanelContainer", _frame("window"))
	t.set_stylebox("panel", "TabContainer", _frame("window"))
	t.set_type_variation("BarPanel", "PanelContainer")
	t.set_stylebox("panel", "BarPanel", _frame("bar"))
	t.set_type_variation("SlotPanel", "PanelContainer")
	t.set_stylebox("panel", "SlotPanel", _frame("slot"))
	var states := {"normal": "button", "hover": "button_hover", "pressed": "button_pressed",
		"disabled": "button_disabled", "hover_pressed": "button_pressed"}
	for st in states:
		t.set_stylebox(st, "Button", _frame(states[st]))
		t.set_stylebox(st, "OptionButton", _frame(states[st]))
	# Il pulsante che conclude (fine turno, combatti): rosso.
	t.set_type_variation("MainButton", "Button")
	t.set_stylebox("normal", "MainButton", _frame("main"))
	t.set_stylebox("hover", "MainButton", _frame("main_hover"))
	t.set_stylebox("pressed", "MainButton", _frame("button_pressed"))
	for type in ["Button", "OptionButton", "CheckBox", "TabContainer"]:
		t.set_stylebox("focus", type, StyleBoxEmpty.new())
	t.set_stylebox("tab_focus", "TabContainer", StyleBoxEmpty.new())
	t.set_stylebox("tab_selected", "TabContainer", _frame("button_hover"))
	t.set_stylebox("tab_unselected", "TabContainer", _frame("button"))
	t.set_stylebox("tab_hovered", "TabContainer", _frame("button_hover"))
	t.set_stylebox("normal", "LineEdit", _frame("field"))
	t.set_stylebox("focus", "LineEdit", _frame("field"))
	for st in ["normal", "hover", "pressed", "hover_pressed", "disabled"]:
		var flat := StyleBoxEmpty.new()
		flat.set_content_margin_all(3)
		t.set_stylebox(st, "CheckBox", flat)
	t.set_color("font_hover_color", "CheckBox", Color("ffffff"))
	t.set_color("font_pressed_color", "CheckBox", Color("fff6cc"))
	t.set_constant("h_separation", "CheckBox", 6)
	for ic in ["checked", "unchecked"]:
		t.set_icon(ic, "CheckBox", load("res://assets/ui/check_%s.png" % ("on" if ic == "checked" else "off")))
	for type in ["PopupMenu", "TooltipPanel", "PopupPanel", "AcceptDialog"]:
		t.set_stylebox("panel", type, _frame("bar"))
	for side in ["scroll", "grabber", "grabber_highlight", "grabber_pressed"]:
		for bar in ["VScrollBar", "HScrollBar"]:
			var sb := StyleBoxFlat.new()
			sb.bg_color = {"scroll": Color("0b0e26"), "grabber": Color("b57c2c"), "grabber_highlight": Color("f8dc86"),
				"grabber_pressed": Color("e0ae48")}[side]
			sb.set_content_margin_all(3)
			t.set_stylebox(side, bar, sb)
	for part in [["background", "bar_back"], ["fill", "bar_fill"]]:
		var pb := StyleBoxTexture.new()
		pb.texture = load("res://assets/ui/%s.png" % part[1])
		pb.set_texture_margin_all(3)
		t.set_stylebox(part[0], "ProgressBar", pb)
	var line := StyleBoxLine.new()
	line.color = Color("7d4e1e")
	t.set_stylebox("separator", "HSeparator", line)
	# Ombra di un pixel sotto le scritte: staccano da ogni sfondo.
	for type in ["Label", "RichTextLabel"]:
		t.set_color("font_shadow_color", type, Color("0b0a1a"))
		t.set_constant("shadow_offset_x", type, 1)
		t.set_constant("shadow_offset_y", type, 1)
	for type in ["Label", "LineEdit", "CheckBox", "PopupMenu"]:
		t.set_color("font_color", type, Color("f4ecd8"))
	t.set_color("default_color", "RichTextLabel", Color("f4ecd8"))
	for type in ["Button", "OptionButton", "TabContainer"]:
		t.set_color("font_color", type, Color("fff6cc"))
		t.set_color("font_hover_color", type, Color("ffffff"))
		t.set_color("font_disabled_color", type, Color("717385"))
	return t


func _frame(name: String) -> StyleBoxTexture:
	var s := StyleBoxTexture.new()
	s.texture = load("res://assets/ui/%s.png" % name)
	var m: Array = FRAMES[name]
	for side in [SIDE_LEFT, SIDE_TOP, SIDE_RIGHT, SIDE_BOTTOM]:
		s.set_texture_margin(side, m[0])
		s.set_content_margin(side, m[1] if side in [SIDE_LEFT, SIDE_RIGHT] else m[2])
	if name in ["window", "bar"]:
		# La trama si ripete invece di allungarsi.
		s.axis_stretch_horizontal = StyleBoxTexture.AXIS_STRETCH_MODE_TILE
		s.axis_stretch_vertical = StyleBoxTexture.AXIS_STRETCH_MODE_TILE
	return s


## Rullino (`--film=MS`): fotogrammi della battaglia a intervalli regolari,
## tenuti in memoria e salvati alla fine per non rallentare la scena.
var _film_t := 0.0
var _film_wait := 0.0
var _film: Array[Image] = []

func _process(delta: float) -> void:
	if not opts.has("film") or not (current is BattleScreen):
		return
	if _film_wait < float(opts.get("film-from", "0")):
		_film_wait += delta
		return
	_film_t += delta * 1000.0
	if _film_t >= float(opts["film"]):
		_film_t = 0.0
		if not DisplayServer.window_can_draw():
			RenderingServer.force_draw(false)  # finestra coperta: Godot non ridisegna da solo
		_film.append(get_viewport().get_texture().get_image())
		if _film.size() >= 60:
			var dir := str(opts.get("shots", "."))
			for i in _film.size():
				_film[i].save_png("%s/film_%02d.png" % [dir, i])
			finish(0, "FILM")


func _parse_args() -> void:
	for a in OS.get_cmdline_user_args():
		if not a.begins_with("--"):
			continue
		var kv := a.substr(2).split("=", true, 1)
		opts[kv[0]] = kv[1] if kv.size() > 1 else true


func autoplay() -> bool:
	return opts.get("autoplay", false)


func _switch(screen: Control) -> void:
	if current != null:
		remove_child(current)
		current.queue_free()
	current = screen
	add_child(screen)
	UI.full_rect(screen)


func show_login() -> void:
	var s := LoginScreen.new()
	s.main = self
	_switch(s)


func show_menu() -> void:
	var s := MenuScreen.new()
	s.main = self
	_switch(s)


func show_world() -> void:
	var s := WorldScreen.new()
	s.main = self
	_switch(s)


func start_online_battle(matched: Dictionary, raw: String) -> void:
	var s := BattleScreen.new()
	s.main = self
	s.setup_online(matched, raw)
	_switch(s)


func start_local_battle() -> void:
	var s := BattleScreen.new()
	s.main = self
	s.setup_local(int(opts["seed"]) if opts.has("seed") else randi())
	_switch(s)


## Aspetta che un fotogramma sia disegnato. Una finestra ridotta a icona non
## disegna da sola: lì il fotogramma si chiede apposta, altrimenti l'attesa
## non finirebbe mai.
func drawn() -> void:
	var done := [false]
	RenderingServer.frame_post_draw.connect(func() -> void: done[0] = true, CONNECT_ONE_SHOT)
	while not done[0]:
		await get_tree().process_frame
		if not done[0] and not DisplayServer.window_can_draw():
			RenderingServer.force_draw(false)


## Salva una schermata se richiesto da `--shots`.
func shot(name: String) -> void:
	if not opts.has("shots"):
		return
	await drawn()
	var dir := str(opts["shots"])
	DirAccess.make_dir_recursive_absolute(dir)
	var path := "%s/%s.png" % [dir, name]
	get_viewport().get_texture().get_image().save_png(path)
	printerr("SCHERMATA ", path)


## Fine della partita automatica: torna al menu, fotografa e chiude.
func autoplay_after_battle(summary: String) -> void:
	show_menu()
	await get_tree().create_timer(1.0).timeout
	if str(opts.get("mode", "")) in ["coop", "war"] and current != null:
		await current.open_tab("Clan")
	if str(opts.get("mode", "")) == "campaign":
		show_world()
	await get_tree().create_timer(1.5).timeout
	await shot("menu_dopo_partita")
	if opts.has("shots") and current != null and current.has_method("autoplay_stats_shots"):
		await current.autoplay_stats_shots()
	finish(0, summary)


func finish(code: int, summary: String) -> void:
	printerr("AUTOPLAY ", summary)
	get_tree().quit(code)


## Nei pacchetti distribuiti, `server.txt` accanto all'eseguibile indica il
## server predefinito; `--server=URL` ha comunque la precedenza.
func _read_default_server() -> void:
	if not OS.has_feature("template"):
		return
	var path := OS.get_executable_path().get_base_dir().path_join("server.txt")
	if not FileAccess.file_exists(path):
		return
	var url := FileAccess.get_file_as_string(path).strip_edges().trim_suffix("/")
	if url.begins_with("http://") or url.begins_with("https://"):
		Net.base_url = url


func _autoplay_login() -> void:
	var user := str(opts["user"])
	var pw := str(opts.get("pass", "password-lunga"))
	if opts.has("shots"):
		show_login()
		await get_tree().create_timer(1.5).timeout
		await shot("accesso")
	var err := await Net.auth(true, user, pw)
	if err != "":
		err = await Net.auth(false, user, pw)
	if err != "":
		finish(1, "accesso fallito: " + err)
		return
	show_menu()
