extends Control
## Schermata di battaglia: online (il server decide) o schermaglia locale.
##
## Il motore Rust (`TacticaEngine`) fornisce caselle raggiungibili, bersagli,
## anteprime e suggerimenti; in locale risolve anche le azioni.

const Sprites := preload("res://scripts/sprites.gd")
const UI := preload("res://scripts/ui.gd")
const Board3D := preload("res://scripts/board3d.gd")
const Items := preload("res://scripts/items.gd")
const Glyphs := preload("res://scripts/glyphs.gd")
const DIR_NAMES := [["N", "Nord"], ["E", "Est"], ["S", "Sud"], ["W", "Ovest"]]

var main: Node
var online := false
var my_team := 0
var opponent := "IA"
## Unità comandate da questo giocatore (in cooperativa solo una parte della squadra).
var mine := {}
var allies: Array = []
var mission: Dictionary = {}
var war: Dictionary = {}
var match_mode := ""
## Nemesi presente in questa partita: {unit, name, wins, losses, kills, text}.
var nemesis: Dictionary = {}
var tutorial_step := -1
var _tutorial: PanelContainer
var _tutorial_text: RichTextLabel
const TUTORIAL := [
	"1/4 · Tocca a una tua unità (la freccia dorata). Premi «Muovi» e scegli una casella blu: sono quelle che può raggiungere.",
	"2/4 · Scegli un'abilità e passa il mouse sulle caselle rosse: vedi danni, probabilità di colpire ed eventuali statuti violati. Clicca per agire.",
	"3/4 · Premi «Fine turno» e scegli dove guardare: chi attacca alle spalle o di fianco colpisce più facilmente.",
	"4/4 · In alto ci sono gli Statuti di questa battaglia: se li violi l'unità viene sospesa, alla seconda volta espulsa. Ora tocca a te: buona fortuna!",
]
var engine: TacticaEngine
var snapshot: Dictionary = {}
var units: Array = []

var mode := "idle"  # idle | move | ability | facing
var sel_ability := ""
var abilities: Array = []
var reach := {}
var targets := {}
var busy := false
var ended := false
var my_actions := 0
var shots_taken := {}

var board: Board3D
var _vp: SubViewport
var _view: TextureRect
## Pannelli che coprono la mappa: l'inquadratura si centra nello spazio libero fra di loro.
var _panels: Array[Control] = []
var _hud: Control
var _top: Label
var _card: RichTextLabel
## Barre di HP e MP disegnate sotto il ritratto.
var _bars: Control
var _card_unit := -1
var _backdrop: TextureRect
var _face: TextureRect
var _card_head: RichTextLabel
var _actions: VBoxContainer
var _log: RichTextLabel
var _hint: RichTextLabel
## Testo della barra in basso per la modalità attuale (senza le informazioni sulla casella).
var _base_hint := ""
var _overlay: Control
## Velo dietro la finestra al centro.
var _dim: Control
## Comandi sempre visibili in fondo al pannello: fine turno, mossa dell'IA, resa.
var _footer: VBoxContainer
## Connessione persa: si riprova finché la partita non torna o non è finita.
var _offline := false
var _retries := 0
const RETRY_SECS := 3.0

# Regia: ogni aggiornamento diventa una scena di qualche secondo. Le battute in
# calendario (`_cues`) partono al loro momento; gli aggiornamenti che arrivano
# intanto dal server aspettano in `_inbox`.
var _clock := 0.0
var _cues: Array = []  # [istante, Callable]
var _scene_end := 0.0
var _inbox: Array = []
## Il pannello mostra già l'unità di turno (falso mentre la scena è in corso).
var _turn_shown := true
## Tela degli effetti, fra la mappa e le scritte.
var _fx_view: TextureRect
## Prossimi turni: indici delle unità.
var _order: PackedInt32Array = []
var _omen: Dictionary = {}
var _last_bark := -9.0
var _banner_box: Control
## Chi ha già meno di un terzo degli HP ha già detto la sua.
var _hurt_said := {}


func setup_online(matched: Dictionary, raw: String) -> void:
	online = true
	my_team = int(matched["team"])
	opponent = str(matched.get("opponent", "?"))
	for i in matched.get("mine", []):
		mine[int(i)] = true
	allies = matched.get("allies", [])
	match_mode = str(matched.get("mode", ""))
	if matched.get("mission") is Dictionary:
		mission = matched["mission"]
		if bool(mission.get("tutorial", false)):
			tutorial_step = 0
	if matched.get("war") is Dictionary:
		war = matched["war"]
	if matched.get("nemesis") is Dictionary:
		nemesis = matched["nemesis"]
	engine = TacticaEngine.new()
	engine.set_snapshot_from_message(raw)


func setup_local(seed: int) -> void:
	online = false
	my_team = 0
	opponent = "IA locale"
	var a := TacticaEngine.demo_party_json(0, 4, seed)
	var b := TacticaEngine.demo_party_json(1, 4, seed)
	var both := a.substr(0, a.length() - 1) + "," + b.substr(1)
	engine = TacticaEngine.new_local(seed, both, 2)


func _ready() -> void:
	# Musica: fra giocatori o clan, contro un campione, oppure battaglia normale.
	if not war.is_empty() or match_mode.to_lower() == "pvp":
		Sfx.music("battle2")
	elif bool(mission.get("hunt", false)):
		Sfx.music("boss")
	else:
		Sfx.music("battle")
	_build_ui()
	if online:
		Net.ws_message.connect(_on_ws)
		Net.ws_closed.connect(_on_ws_closed)
	refresh()
	board.painter = engine
	_fit_board()
	board.set_map(snapshot["map"])
	_backdrop.texture = preload("res://scripts/art.gd").tex("backdrop_" + board._biome)
	resized.connect(_fit_board)
	_log_line("[b]Statuti:[/b] " + ", ".join(engine.statute_names()))
	board.fx.set_weather(str(_omen.get("key", "")))
	if not _omen.is_empty():
		_log_line("[b]Presagio:[/b] [color=#fc6]%s[/color] — %s" % [_omen["name"], _omen["text"]])
	if tutorial_step >= 0:
		_tutorial_text = RichTextLabel.new()
		_tutorial_text.bbcode_enabled = true
		_tutorial_text.fit_content = true
		_tutorial_text.custom_minimum_size = Vector2(500, 0)
		_tutorial = UI.panel(_tutorial_text, 0)
		_tutorial.set_anchors_and_offsets_preset(Control.PRESET_CENTER_TOP)
		_tutorial.offset_top = TOP_H + 4
		_tutorial.offset_left = -250
		_tutorial.offset_right = 270
		_tutorial.mouse_filter = Control.MOUSE_FILTER_IGNORE
		add_child(_tutorial)
		_tutorial_update()
	_opening()
	_after_change()


# ------------------------------------------------------------------ interfaccia

func _build_ui() -> void:
	# Lo schermo intero non deve trattenere il mouse: gli eventi sopra la mappa
	# devono arrivare a _unhandled_input (passaggio e clic sulle caselle). I
	# pannelli restano a bloccarli dove servono i loro pulsanti.
	mouse_filter = Control.MOUSE_FILTER_IGNORE
	var bg := ColorRect.new()
	bg.color = Color(0.09, 0.1, 0.13)
	bg.mouse_filter = Control.MOUSE_FILTER_IGNORE
	UI.full_rect(bg)
	add_child(bg)
	_backdrop = TextureRect.new()
	_backdrop.stretch_mode = TextureRect.STRETCH_KEEP_ASPECT_COVERED
	_backdrop.expand_mode = TextureRect.EXPAND_IGNORE_SIZE
	_backdrop.mouse_filter = Control.MOUSE_FILTER_IGNORE
	UI.full_rect(_backdrop)
	add_child(_backdrop)
	_vp = SubViewport.new()
	_vp.transparent_bg = true
	_vp.own_world_3d = true
	_vp.render_target_update_mode = SubViewport.UPDATE_ALWAYS
	_vp.canvas_item_default_texture_filter = Viewport.DEFAULT_CANVAS_ITEM_TEXTURE_FILTER_NEAREST
	add_child(_vp)
	board = Board3D.new()
	_vp.add_child(board)
	_view = TextureRect.new()
	_view.texture = _vp.get_texture()
	_view.texture_filter = CanvasItem.TEXTURE_FILTER_NEAREST
	_view.mouse_filter = Control.MOUSE_FILTER_IGNORE
	add_child(_view)
	_fx_view = TextureRect.new()
	_fx_view.texture_filter = CanvasItem.TEXTURE_FILTER_NEAREST
	_fx_view.mouse_filter = Control.MOUSE_FILTER_IGNORE
	var add := CanvasItemMaterial.new()
	add.blend_mode = CanvasItemMaterial.BLEND_MODE_PREMULT_ALPHA
	_fx_view.material = add
	add_child(_fx_view)
	_hud = Control.new()
	_hud.mouse_filter = Control.MOUSE_FILTER_IGNORE
	UI.full_rect(_hud)
	_hud.draw.connect(func() -> void:
		board.draw_hud(_hud, 1.0, _hud.get_theme_default_font())
		_draw_order())
	add_child(_hud)

	var top := UI.panel(UI.label(""), 0)
	top.theme_type_variation = "BarPanel"
	_top = top.get_child(0).get_child(0)
	_top.clip_text = true
	_top.text_overrun_behavior = TextServer.OVERRUN_TRIM_ELLIPSIS
	_top.mouse_filter = Control.MOUSE_FILTER_PASS
	top.set_anchors_and_offsets_preset(Control.PRESET_TOP_WIDE)
	top.offset_left = GAP
	top.offset_right = -GAP
	top.offset_top = GAP
	add_child(top)

	var left := UI.vbox(5)
	# Ritratto con nome, popolo, classe e livello accanto; barre e statistiche sotto.
	var card_row := UI.hbox(7)
	_face = TextureRect.new()
	_face.custom_minimum_size = Vector2(64, 64)
	var slot := PanelContainer.new()
	slot.theme_type_variation = "SlotPanel"
	slot.size_flags_vertical = Control.SIZE_SHRINK_BEGIN
	slot.add_child(_face)
	card_row.add_child(slot)
	_card_head = RichTextLabel.new()
	_card_head.bbcode_enabled = true
	_card_head.fit_content = true
	_card_head.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	_card_head.size_flags_vertical = Control.SIZE_SHRINK_CENTER
	card_row.add_child(_card_head)
	left.add_child(card_row)
	_bars = Control.new()
	_bars.custom_minimum_size = Vector2(0, 32)
	_bars.draw.connect(_draw_bars)
	left.add_child(_bars)
	_card = RichTextLabel.new()
	_card.bbcode_enabled = true
	_card.fit_content = true
	_card.custom_minimum_size = Vector2(LEFT_W - 32, 0)
	left.add_child(_card)
	left.add_child(_view_row())
	# Le abilità possono essere tante: scorrono. Quel che serve a chiudere il
	# turno sta fuori dallo scorrimento, sempre raggiungibile.
	_actions = UI.vbox(4)
	var scroll := UI.scroll(_actions)
	scroll.custom_minimum_size = Vector2(0, 72)
	left.add_child(scroll)
	_footer = UI.vbox(4)
	left.add_child(_footer)
	var lp := UI.panel(left)
	lp.set_anchors_and_offsets_preset(Control.PRESET_LEFT_WIDE)
	lp.offset_left = GAP
	lp.offset_top = TOP_H
	lp.offset_right = GAP + LEFT_W
	lp.offset_bottom = -GAP
	add_child(lp)
	lp.resized.connect(_frame_board)

	_log = RichTextLabel.new()
	_log.bbcode_enabled = true
	_log.scroll_following = true
	UI.make_small(_log)
	_log.size_flags_vertical = Control.SIZE_EXPAND_FILL
	var rp := UI.panel(_log)
	rp.set_anchors_and_offsets_preset(Control.PRESET_RIGHT_WIDE)
	rp.offset_top = TOP_H
	rp.offset_left = -RIGHT_W - GAP
	rp.offset_right = -GAP
	rp.offset_bottom = -GAP
	add_child(rp)

	_hint = RichTextLabel.new()
	_hint.bbcode_enabled = true
	_hint.fit_content = true
	var hp := UI.panel(_hint, 0)
	hp.theme_type_variation = "BarPanel"
	hp.set_anchors_and_offsets_preset(Control.PRESET_BOTTOM_WIDE)
	hp.offset_left = GAP * 2 + LEFT_W
	hp.offset_right = -GAP * 2 - RIGHT_W
	hp.offset_top = -46
	hp.offset_bottom = -GAP
	hp.grow_vertical = Control.GROW_DIRECTION_BEGIN
	hp.mouse_filter = Control.MOUSE_FILTER_IGNORE
	add_child(hp)
	_panels = [top, lp, rp, hp]


## Misure dei pannelli a 960x540.
const GAP := 3
const TOP_H := 32
const LEFT_W := 196
const RIGHT_W := 176


func _draw_bars() -> void:
	if _card_unit < 0 or _card_unit >= units.size():
		return
	var u: Dictionary = units[_card_unit]
	var f: Font = _bars.get_theme_font("font", "Label")
	var rows := [["HP", int(u["hp"]), int(u["max_hp"]), Color("d9483c"), Color("ff9a78"), Color("7a1c28")],
		["MP", int(u["mp"]), int(u["max_mp"]), Color("3b7ce2"), Color("8cc8ff"), Color("1b3a8a")]]
	for i in 2:
		var y := i * 16
		var row: Array = rows[i]
		var full := Rect2(24, y + 1, _bars.size.x - 24, 13)
		_bars.draw_string(f, Vector2(0, y + 13), row[0], HORIZONTAL_ALIGNMENT_LEFT, -1, UI.FONT_M, UI.ACCENT)
		_bars.draw_rect(full, Color("0b0a1a"))
		_bars.draw_rect(full.grow(-1), Color("7d4e1e"))
		_bars.draw_rect(full.grow(-2), Color("0e1230"))
		var inner := full.grow(-2)
		inner.size.x = roundf(inner.size.x * clampf(float(row[1]) / maxf(1.0, row[2]), 0.0, 1.0))
		_bars.draw_rect(inner, row[3])
		_bars.draw_rect(Rect2(inner.position, Vector2(inner.size.x, 2)), row[4])
		_bars.draw_rect(Rect2(inner.position + Vector2(0, inner.size.y - 3), Vector2(inner.size.x, 3)), row[5])
		var txt := "%d/%d" % [row[1], row[2]]
		var tw := f.get_string_size(txt, HORIZONTAL_ALIGNMENT_LEFT, -1, UI.FONT_M).x
		var at := Vector2(roundf(full.get_center().x - tw / 2.0), y + 13)
		for o in [Vector2(1, 0), Vector2(-1, 0), Vector2(0, 1), Vector2(0, -1)]:
			_bars.draw_string(f, at + o, txt, HORIZONTAL_ALIGNMENT_LEFT, -1, UI.FONT_M, Color("0b0a1a"))
		_bars.draw_string(f, at, txt, HORIZONTAL_ALIGNMENT_LEFT, -1, UI.FONT_M, Color.WHITE)


var _dragging := false


## La scena 3D ha la stessa risoluzione del gioco: un pixel per pixel.
func _fit_board() -> void:
	if _vp == null:
		return
	_vp.size = Vector2i(maxi(1, int(size.x)), maxi(1, int(size.y)))
	_view.position = Vector2.ZERO
	_view.size = Vector2(_vp.size)
	_frame_board()
	_frame_board.call_deferred()


## Spazio della mappa libero dai pannelli (barra in alto, pannelli laterali,
## suggerimento in basso), in pixel della SubViewport.
func _frame_board() -> void:
	if _vp == null or _panels.size() < 4:
		return
	var top: Control = _panels[0]
	var lp: Control = _panels[1]
	var rp: Control = _panels[2]
	var hp: Control = _panels[3]
	var r := Rect2(Vector2(lp.position.x + lp.size.x, top.position.y + top.size.y), Vector2.ZERO)
	r.end = Vector2(rp.position.x, hp.position.y)
	if r.size.x < 120.0 or r.size.y < 120.0:
		r = Rect2(Vector2.ZERO, size)
	board.set_frame(r, Vector2(_vp.size))


func _vp_mouse() -> Vector2:
	return get_local_mouse_position()


## Posizione di un evento del mouse in coordinate della SubViewport.
func _event_vp(event: InputEventMouse) -> Vector2:
	return (get_global_transform().affine_inverse() * event.global_position)


func _process(delta: float) -> void:
	_clock += delta
	if _hud != null:
		_hud.queue_redraw()
	if _fx_view != null and board != null:
		var tex: ImageTexture = board.fx.texture()
		if tex != null:
			_fx_view.texture = tex
			_fx_view.size = tex.get_size() * board.mag
		# Scossa: lo schermo trema a pixel interi e si smorza da solo.
		var k: float = board.fx.shake()
		var off := Vector2.ZERO
		if k > 0.3:
			off = Vector2(randf_range(-k, k), randf_range(-k, k) * 0.7).round()
		_view.position = off
		_fx_view.position = off
	while not _cues.is_empty() and _clock >= float(_cues[0][0]):
		var cue: Callable = _cues.pop_front()[1]
		cue.call()
	if not _inbox.is_empty() and _clock >= _scene_end:
		var next: Array = _inbox.pop_front()
		if str(next[0].get("type", "")) == "ended":
			_show_end_online(next[0])
		else:
			_apply_update(next[0], next[1])


## Mette in calendario una battuta fra `delay` secondi.
func _cue(delay: float, what: Callable) -> void:
	var at := _clock + maxf(0.0, delay)
	var i := _cues.size()
	while i > 0 and float(_cues[i - 1][0]) > at:
		i -= 1
	_cues.insert(i, [at, what])


func _sound(name: String, delay := 0.0, volume := 0.0) -> void:
	if delay <= 0.01:
		Sfx.play(name, volume)
	else:
		_cue(delay, func() -> void: Sfx.play(name, volume))


## 1 = la partita aspetta la fine delle scene; 0 = nelle partite automatiche no,
## a meno di `--paced`.
func _pace() -> float:
	return 0.0 if main.autoplay() and not main.opts.has("paced") else 1.0


## Rilegge lo stato dal motore. Con `quiet` il pannello e la freccia restano
## sull'unità di prima: ci pensa la fine della scena.
func refresh(quiet := false) -> void:
	snapshot = JSON.parse_string(engine.snapshot_json())
	units = JSON.parse_string(engine.units_view_json())
	_omen = JSON.parse_string(engine.omen_json())
	var obj: Variant = snapshot.get("objective")
	board.champion = int(obj["Champion"]) if obj is Dictionary and obj.has("Champion") else -1
	board.units = units
	if not quiet:
		_show_ground()
	var turn_txt := "Turno %d" % int(snapshot["turn"])
	if not war.is_empty():
		var t: Array = war["tags"]
		var n: Array = war["names"]
		var cup := "" if war.get("tournament") == null else "Torneo «%s» · " % war["tournament"]
		_top.text = "%s · %sGuerra: [%s] %s contro [%s] %s · Tu: %s · %s · Statuti: %s" % [
			turn_txt, cup, t[0], n[0], t[1], n[1], "[%s]" % t[my_team], engine.biome_name(),
			", ".join(engine.statute_names())]
	elif not mission.is_empty():
		var goal := "abbatti il campione" if bool(mission.get("hunt", false)) else "sconfiggi tutti i nemici"
		_top.text = "%s · %s (%s) · Obiettivo: %s · %s · Statuti: %s · Con: %s" % [
			turn_txt, mission["name"], mission["difficulty_name"], goal, engine.biome_name(),
			", ".join(engine.statute_names()), ", ".join(allies) if not allies.is_empty() else "—"]
	else:
		_top.text = "%s · %s · Statuti: %s · Avversario: %s · Tu: squadra %s" % [
			turn_txt, engine.biome_name(), ", ".join(engine.statute_names()), opponent,
			"blu" if my_team == 0 else "rossa"]
	var healing := engine.healing_pct()
	if healing < 100:
		_top.text += " · Cure al %d%%" % healing
	var tips: Array[String] = []
	if not _omen.is_empty():
		_top.text = "%s · " % _omen["name"] + _top.text
		tips.append("Presagio: %s\n%s" % [_omen["name"], _omen["text"]])
	tips.append("Statuti:\n" + "\n".join(engine.statute_names()))
	_top.tooltip_text = "\n\n".join(tips)
	if not quiet:
		_show_turn()


## Bottino e campi sulla mappa, com'è adesso.
func _show_ground() -> void:
	board.loot = snapshot.get("loot", [])
	board.fields = snapshot.get("fields", [])


## Freccia, scheda, comandi e ordine dei turni sull'unità di turno.
func _show_turn() -> void:
	_turn_shown = true
	_order = engine.turn_order(9)
	board.active = _active()
	_show_card(_active())
	_rebuild_actions()


func _active() -> int:
	var a: Variant = snapshot.get("active")
	return -1 if a == null else int(a)


func my_turn() -> bool:
	var a := _active()
	if ended or not _turn_shown or bool(snapshot.get("finished", false)) or a < 0:
		return false
	if not mine.is_empty():
		return mine.has(a)
	return int(units[a]["team"]) == my_team


func _tutorial_update() -> void:
	if _tutorial == null:
		return
	if tutorial_step >= TUTORIAL.size():
		_tutorial.visible = false
		return
	_tutorial_text.text = "[color=#fc6]Tutorial[/color]  " + TUTORIAL[tutorial_step]


## Avanza il tutorial in base agli eventi delle proprie unità.
func _tutorial_events(msg: Dictionary) -> void:
	if tutorial_step < 0:
		return
	for e in msg.get("events", []):
		if not (e is Dictionary) or e.is_empty():
			continue
		var kind: String = e.keys()[0]
		var v: Variant = e[kind]
		var own: bool = v is Dictionary and v.has("unit") and mine.has(int(v["unit"]))
		if tutorial_step == 0 and kind == "Moved" and own:
			tutorial_step = 1
		elif tutorial_step == 1 and kind == "AbilityUsed" and own:
			tutorial_step = 2
		elif tutorial_step == 2 and kind == "TurnStarted" and not own:
			tutorial_step = 3
		elif tutorial_step == 3 and kind == "TurnStarted" and own:
			tutorial_step = 4
	_tutorial_update()


func _show_card(i: int) -> void:
	_card_unit = i
	_bars.queue_redraw()
	if i < 0 or i >= units.size():
		_card.text = ""
		_card_head.text = ""
		_face.texture = null
		return
	var u: Dictionary = units[i]
	_face.texture = Sprites.face_texture(str(u["class"]), int(u["team"]), str(u.get("people", "human")))
	var st: Dictionary = u["stats"]
	var team_col := "#6b9cff" if int(u["team"]) == 0 else "#ff7b6b"
	# MOV e salto effettivi: in verde se migliorati da status o oggetti, in rosso se ridotti.
	var mv := _delta(int(st["mov"]), int(st.get("base_mov", st["mov"])))
	var jp := _delta(int(st["jump"]), int(st.get("base_jump", st["jump"])))
	_card_head.text = "[b][color=%s]%s[/color][/b]\n%s · Lv %d\n%s" % [
		team_col, u["name"], u.get("people_name", ""), int(u["level"]), u["class_name"]]
	var cells := [["ATK", int(st["atk"])], ["DEF", int(st["def"])], ["MAG", int(st["mag"])], ["RES", int(st["res"])],
		["VEL", int(st["spd"])], ["SCH", int(st["evade"])], ["MOV", mv], ["SALTO", jp]]
	_card.text = "[table=4]"
	for c in cells:
		_card.text += "[cell padding=0,0,8,0][color=#9395a2]%s[/color][/cell][cell padding=0,0,14,0]%s[/cell]" % c
	_card.text += "[/table]"
	var sts: Array[String] = []
	for status in u.get("statuses", []):
		sts.append(UI.hint(str(status.get("text", "")), "[color=%s]%s (%d)[/color]" % [
			"#f9a" if bool(status["negative"]) else "#9fc", status["name"], int(status["turns"])]))
	if not sts.is_empty():
		_card.text += "\n" + ", ".join(sts)
	var traits: Array[String] = [UI.hint(str(u.get("temper_text", "")), "[color=#fc6]%s[/color]" % u.get("temper", ""))]
	if u.get("reflex") != null:
		traits.append(UI.hint("Reazione: %s" % u.get("reflex_text", ""), "[color=%s]%s[/color]" % [
			"#c9f" if bool(u.get("reflex_ready", true)) else "#777", u["reflex"]]))
	if u.get("second") != null:
		traits.append("[hint=Seconda scuola: può usare anche queste abilità]%s[/hint]" % u["second"])
	_card.text += "\n" + " · ".join(traits)
	if int(nemesis.get("unit", -1)) == i:
		_card.text += "\n[color=#f66]%s[/color]" % UI.hint(str(nemesis.get("text", "")), "La tua nemesi")
	elif bool(u.get("elite", false)):
		_card.text += "\n[color=#f96]Avversario d'élite[/color]"
	if not mine.is_empty() and int(u["team"]) == my_team:
		_card.text += "\n[color=#9cf]%s[/color]" % ("Tua unità" if mine.has(i) else "Unità di un alleato")
	if int(u["penalties"]) > 0:
		_card.text += "\n[color=#f96]Sanzioni: %d[/color]" % int(u["penalties"])


## Terreno di una casella (per il suono dei passi).
func _terrain_at(p: Vector2i) -> String:
	if p.x < 0 or p.y < 0 or p.x >= board.w or p.y >= board.h:
		return "Grass"
	return str(board.tiles[p.y * board.w + p.x]["terrain"])


func _delta(now: int, base: int) -> String:
	if now > base:
		return "[color=#7f7]%d[/color]" % now
	if now < base:
		return "[color=#f88]%d[/color]" % now
	return str(now)


## Telecamera e stile; i comandi da tastiera e mouse sono nei suggerimenti.
func _view_row() -> Control:
	var view := UI.hbox(4)
	for b in [["<", func() -> void: board.rotate_by(-90.0), "Ruota la mappa (Q)"],
			[">", func() -> void: board.rotate_by(90.0), "Ruota la mappa (E)"],
			["Vista", func() -> void: board.reset_view(),
				"Vista iniziale (R)\nRotella: zoom\nTasto centrale: orbita, con Maiusc sposta"]]:
		var btn := UI.button(b[0], b[1])
		btn.tooltip_text = b[2]
		view.add_child(btn)
	return view


func _rebuild_actions() -> void:
	UI.clear(_actions)
	UI.clear(_footer)
	if ended:
		return
	if not my_turn():
		var who := "Turno dell'avversario..."
		var a := _active()
		if not mine.is_empty() and a >= 0 and int(units[a]["team"]) == my_team:
			who = "Turno di un alleato..."
		_actions.add_child(UI.label(who if not busy else "In attesa...", 0, UI.MUTED))
		if mode != "idle":
			_set_mode("idle")
		if online:
			_footer.add_child(_leave_button())
		return
	var a := _active()
	if not bool(snapshot["moved"]):
		_actions.add_child(UI.button("Muovi", func() -> void: _set_mode("move")))
	if not bool(snapshot["acted"]):
		abilities = JSON.parse_string(engine.abilities_json(a))
		for ab in abilities:
			var key := str(ab["key"])
			var cost := int(ab["mp_cost"])
			var txt := str(ab["name"]) + ("" if cost == 0 else "  %d MP" % cost)
			var b := UI.button(txt, func() -> void: _set_mode("ability", key))
			_fit_text(b)
			b.tooltip_text += "\n%s\n%s" % [_folded(str(ab["text"])), ab["reach"]]
			if ab.get("school") != null:
				b.tooltip_text += "\nScuola: " + str(ab["school"])
			if ab.get("element_key") != null:
				b.icon = Glyphs.icon(str(ab["element_key"]))
			b.disabled = not bool(ab["usable"])
			_actions.add_child(b)
		# Consumabili della borsa: usarne uno è l'azione del turno.
		var bag: Array = units[a].get("bag", [])
		for slot in bag.size():
			var it: Variant = bag[slot]
			if it == null:
				continue
			var item_key := str(it["key"])
			var sl: int = slot
			var ib := UI.button("◈ " + str(it["name"]), func() -> void: _set_mode("item", str(sl)))
			_fit_text(ib)
			ib.tooltip_text = Items.plain(Items.describe(item_key))
			ib.add_theme_color_override("font_color", Items.color_of(item_key))
			_actions.add_child(ib)
	if mode == "facing":
		_footer.add_child(UI.label("Dove guarda a fine turno?", 0, UI.ACCENT))
		var row := UI.hbox(4)
		for d in DIR_NAMES:
			var key: String = d[0]
			row.add_child(UI.button(d[1], func() -> void: _send(TacticaEngine.make_end_turn(key))))
		_footer.add_child(row)
		_footer.add_child(UI.button("Annulla", func() -> void:
			_set_mode("idle")
			_rebuild_actions()))
		return
	var done := UI.button("Fine turno", func() -> void:
		_set_mode("facing")
		_rebuild_actions())
	done.theme_type_variation = "MainButton"
	_footer.add_child(done)
	var last := UI.hbox(4)
	var ai := UI.button("Mossa IA", _ai_step)
	ai.tooltip_text = "Fa scegliere e giocare all'IA la prossima mossa di questa unità"
	last.add_child(ai)
	if online:
		last.add_child(_leave_button())
	_footer.add_child(last)


## Testo a capo ogni 46 caratteri circa, per i suggerimenti (che non lo fanno da soli).
static func _folded(text: String, width := 46) -> String:
	var out := ""
	var col := 0
	for word in text.split(" "):
		if col > 0 and col + word.length() > width:
			out += "\n"
			col = 0
		elif col > 0:
			out += " "
			col += 1
		out += word
		col += word.length()
	return out


## I nomi lunghi si accorciano: il pannello resta largo uguale per ogni unità,
## così la mappa non si sposta. Il testo intero è nel suggerimento.
func _fit_text(b: Button) -> void:
	b.tooltip_text = b.text
	b.clip_text = true
	b.text_overrun_behavior = TextServer.OVERRUN_TRIM_ELLIPSIS


## Abbandonare è una resa: serve un secondo clic entro pochi secondi.
func _leave_button() -> Button:
	var b := UI.button("Abbandona", func() -> void: pass)
	b.pressed.connect(func() -> void:
		if b.has_meta("sure"):
			Net.ws_send({"type": "leave"})
			return
		b.set_meta("sure", true)
		b.text = "Confermi?"
		b.add_theme_color_override("font_color", UI.BAD)
		await get_tree().create_timer(4.0).timeout
		if is_instance_valid(b):
			b.remove_meta("sure")
			b.text = "Abbandona"
			b.remove_theme_color_override("font_color"))
	return b


func _set_mode(m: String, ability := "") -> void:
	mode = m
	sel_ability = ability
	reach.clear()
	targets.clear()
	board.highlight = {}
	board.area = {}
	var a := _active()
	match m:
		"move":
			for p in engine.reachable(a):
				reach[p] = true
				board.highlight[p] = Color(0.22, 0.56, 1.0, 0.95)
			_hint.text = "Scegli dove muovere (clic destro per annullare)"
		"ability":
			# Tutta la portata in rosso tenue; dove c'è un'unità, rosso pieno.
			for p in engine.targets(a, ability):
				targets[p] = true
				board.highlight[p] = Color(1.0, 0.25, 0.2, 1.0) if _unit_at(p) >= 0 else Color(1.0, 0.45, 0.35, 0.7)
			_hint.text = "Scegli il bersaglio (portata in rosso)"
		"item":
			for p in engine.item_targets(a, int(ability)):
				targets[p] = true
				board.highlight[p] = Color(0.45, 0.95, 0.55, 1.0) if _unit_at(p) >= 0 else Color(0.5, 0.95, 0.6, 0.7)
			_hint.text = "Scegli su chi usare l'oggetto"
		"facing":
			_hint.text = "Scegli la direzione: gli attacchi alle spalle colpiscono più facilmente"
		_:
			_hint.text = ""
	_base_hint = _hint.text


func _preview(t: Vector2i) -> void:
	var raw: String = engine.item_preview_json(_active(), int(sel_ability), t) if mode == "item" \
		else engine.preview_json(_active(), sel_ability, t)
	var p: Dictionary = JSON.parse_string(raw)
	board.area = {}
	for c in p.get("area", []):
		board.area[Vector2i(int(c[0]), int(c[1]))] = true
	var parts: Array[String] = []
	for o in p.get("outcomes", []):
		var who := str(o["name"])
		var extra := ""
		if o.get("status") != null:
			extra = " [color=#c9f]%s %d%%[/color]" % [o["status"], int(o["status_chance"])]
		var combo: Variant = o.get("combo")
		if combo is Dictionary:
			extra += " [color=#ff9]%s![/color]" % combo["name"]
		if bool(o.get("pincer", false)):
			extra += " [color=#fc6]in tenaglia[/color]"
		if int(o.get("crit", 0)) > 0:
			extra += " [color=#fa6]critico %d%%[/color]" % int(o["crit"])
		if bool(o.get("cleanse", false)):
			extra += " [color=#9fc]purifica[/color]"
		if int(o["amount"]) == 0 and not bool(o["heal"]):
			parts.append("%s%s" % [who, extra])
			continue
		if bool(o["heal"]):
			parts.append("[color=#7f7]%s +%d[/color]" % [who, int(o["amount"])])
		else:
			var col := "#fc6" if bool(o["ally"]) else "#f88"
			var ko := " KO" if bool(o["lethal"]) else ""
			var times := "" if int(o.get("hits", 1)) < 2 else "×%d" % int(o["hits"])
			parts.append("[color=%s]%s -%d%s (%d%%)%s[/color]%s" % [col, who, int(o["amount"]), times, int(o["hit"]), ko, extra])
	var txt := "  ".join(parts) if not parts.is_empty() else "[color=#999]nessun bersaglio[/color]"
	var v: Array = p.get("violations", [])
	if not v.is_empty():
		txt += "\n[color=#f63][b]Viola lo statuto:[/b] %s → sanzione[/color]" % ", ".join(v)
	_hint.text = txt


func _unhandled_input(event: InputEvent) -> void:
	if ended:
		return
	if event is InputEventKey and event.pressed and not event.echo:
		match event.keycode:
			KEY_Q:
				board.rotate_by(-90.0)
			KEY_E:
				board.rotate_by(90.0)
			KEY_R:
				board.reset_view()
		return
	if event is InputEventMouseButton and event.pressed and event.button_index in [MOUSE_BUTTON_WHEEL_UP, MOUSE_BUTTON_WHEEL_DOWN]:
		board.zoom_by(1.0 if event.button_index == MOUSE_BUTTON_WHEEL_UP else -1.0)
		return
	if event is InputEventMouseButton and event.button_index == MOUSE_BUTTON_MIDDLE:
		_dragging = event.pressed
		if not _dragging:
			board.snap_iso()
		return
	if event is InputEventMouseMotion and _dragging:
		if event.shift_pressed:
			board.pan_by(event.relative)
		else:
			board.rotate_by(-event.relative.x * 0.4, false)
			board.tilt_by(event.relative.y * 0.3)
		return
	if event is InputEventMouseMotion:
		var t := board.pick(_event_vp(event))
		if t != board.hover:
			board.hover = t
			var under := _unit_at(t)
			if under >= 0:
				_show_card(under)
			else:
				_show_card(_active())
			if mode in ["ability", "item"] and targets.has(t):
				_preview(t)
			else:
				_show_tile(t)
	elif event is InputEventMouseButton and event.pressed:
		if event.button_index == MOUSE_BUTTON_RIGHT:
			_set_mode("idle")
			_rebuild_actions()
			return
		if event.button_index != MOUSE_BUTTON_LEFT or not my_turn() or busy:
			return
		var t := board.pick(_event_vp(event))
		if mode == "move" and reach.has(t):
			_send(TacticaEngine.make_move(t.x, t.y))
		elif mode == "ability" and targets.has(t):
			_send(TacticaEngine.make_act(sel_ability, t.x, t.y))
		elif mode == "item" and targets.has(t):
			_send(TacticaEngine.make_use_item(int(sel_ability), t.x, t.y))


## Terreno, altezza ed effetti della casella sotto il cursore, nella barra in basso.
func _show_tile(t: Vector2i) -> void:
	var info: Variant = JSON.parse_string(engine.tile_info_json(t))
	if not (info is Dictionary) or not (info as Dictionary).has("terrain"):
		_hint.text = _base_hint
		return
	var txt := "[color=#ffd27a]%s[/color] · altezza %d" % [str(info["terrain"]).capitalize(), int(info["height"])]
	var fx: Array = info["effects"]
	if not fx.is_empty():
		txt += " · " + ", ".join(PackedStringArray(fx))
	if info.get("field") is Dictionary:
		txt += " · [color=#fa6]%s[/color]: %s" % [info["field"]["name"], info["field"]["text"]]
	if info["unit"] != null:
		txt += " · [color=#9cf]occupata da %s[/color]" % info["unit"]
	var drops: Array = info.get("loot", [])
	if not drops.is_empty():
		var names: Array[String] = []
		for k in drops:
			names.append(Items.bb_name(str(k)))
		txt += " · a terra: " + ", ".join(names)
	_hint.text = txt if _base_hint == "" else _base_hint + "\n" + txt


## Modalità automatica: inquadra il primo bottino caduto e lo fotografa.
func _shot_loot(at: Vector2i) -> void:
	await get_tree().create_timer(0.1).timeout
	board.hover = at
	_show_tile(at)
	await get_tree().process_frame
	await main.shot("battaglia_bottino")


func _unit_at(t: Vector2i) -> int:
	for u in units:
		if bool(u["active"]) and int(u["x"]) == t.x and int(u["y"]) == t.y:
			return int(u["index"])
	return -1


func _log_line(s: String) -> void:
	_log.append_text(s + "\n")


# ------------------------------------------------------------------ azioni

func _send(action_json: String) -> void:
	if action_json == "" or busy:
		return
	_set_mode("idle")
	if my_turn():
		my_actions += 1
	if online:
		busy = true
		Net.ws_send_action(action_json)
		_rebuild_actions()
		return
	var raw := engine.apply_json(action_json)
	var res: Dictionary = JSON.parse_string(raw)
	if res.has("error"):
		_log_line("[color=#f66]%s[/color]" % res["error"])
		push_warning("azione rifiutata: %s -> %s" % [action_json, res["error"]])
		return
	_apply_update(res, raw)


func _ai_step() -> void:
	_send(engine.ai_next_json())


## Aggiorna lo stato e mette in scena quel che è successo.
func _apply_update(msg: Dictionary, raw: String) -> void:
	var before := _active() if not snapshot.is_empty() else -1
	var where := {}
	for u in units:
		where[int(u["index"])] = [Vector2i(int(u["x"]), int(u["y"])), int(u["hp"])]
	if online:
		engine.set_snapshot_from_message(raw)
	busy = false
	refresh(true)
	var length := _announce(msg, raw, where) * _pace()
	_scene_end = _clock + length
	if online:
		_tutorial_events(msg)
	var over := bool(snapshot.get("finished", false))
	if (_active() == before and not over) or length <= 0.0:
		# Stesso turno: si può già scegliere la mossa seguente.
		_show_turn()
		_after_change()
		return
	_turn_shown = false
	_set_mode("idle")
	_rebuild_actions()
	_cue(length, func() -> void:
		_show_turn()
		_after_change())


## Anticipo con cui parte un suono perché il suo colpo cada sull'impatto.
const LEAD := {"slash": 0.1, "slash_heavy": 0.12, "pierce": 0.11, "blunt": 0.12, "armor_break": 0.12, "meteor": 0.48,
	"storm": 0.35, "holy_big": 0.38, "summon": 0.6, "dark": 0.48, "water_big": 0.5, "blizzard": 0.5, "wind_big": 0.5,
	"thunder": 0.02, "drain": 0.15, "clock": 0.5}
## Tinta dei campi per la fiammata di quando compaiono.
const FIELD_FX := {"Fire": ["burst", "fire"], "Ice": ["crystals", "ice"], "Mist": ["cloud", "smoke"],
	"Miasma": ["bubbles", "poison"], "Holy": ["beam", "holy"], "Thorns": ["roots", "life"]}
const GREY := Color(0.8, 0.8, 0.85)


## Mette in scena gli eventi uno dopo l'altro: ogni effetto, numero e suono
## parte quando gli spetta. `where`: casella e HP di ogni unità prima.
## Restituisce i secondi che dura la scena.
func _announce(msg: Dictionary, raw: String, where: Dictionary) -> float:
	for line in engine.describe_message_events(raw):
		_log_line(line)
	var t := 0.0          # adesso, nella scena
	var length := 0.0
	var hits := {}        # colpi già arrivati a ogni unità in questa azione
	var lines := {}       # quando si libera lo spazio sopra ogni unità
	var fx: Dictionary = {}
	var actor := -1
	var ground := 0.0
	var speaker := [-1, "", 0.0]  # chi commenta, che cosa, quando
	var write := func(unit: int, at: float, text: String, color: Color, big := false) -> void:
		var when := maxf(at, float(lines.get(unit, 0.0)))
		lines[unit] = when + (0.34 if big else 0.24)
		if where.has(unit):
			board.add_float(where[unit][0], text, color, when, big)
	for e in msg.get("events", []):
		if not (e is Dictionary) or e.is_empty():
			continue
		var kind: String = e.keys()[0]
		var v: Variant = e[kind]
		if not (v is Dictionary):
			continue
		if kind == "FieldSet":
			var p := Vector2i(int(v["pos"]["x"]), int(v["pos"]["y"]))
			var look: Array = FIELD_FX.get(str(v["kind"]), ["nova", "arcane"])
			board.effect(look[0], look[1], p, 1, t + 0.12)
			ground = maxf(ground, t + 0.2)
			continue
		if not v.has("unit"):
			continue
		var i := int(v["unit"])
		if i < 0 or i >= units.size():
			continue
		var u: Dictionary = units[i]
		if not where.has(i):
			where[i] = [Vector2i(int(u["x"]), int(u["y"])), int(u["hp"])]
		var at: Vector2i = where[i][0]
		match kind:
			"TurnStarted":
				if mine.has(i) or (mine.is_empty() and int(u["team"]) == my_team):
					_sound("turn", t)
			"Moved":
				var to := Vector2i(int(v["to"]["x"]), int(v["to"]["y"]))
				if t > 0.0:
					board.hold_move(i, t)
				var walk := board.walk_time(i)
				var steps := int(roundf(walk * board.WALK))
				for k in steps:
					_cue(t + (k + 0.9) / board.WALK, func() -> void: Sfx.step(_terrain_at(to)))
				where[i][0] = to
				t += walk + 0.05
			"AbilityUsed":
				fx = JSON.parse_string(TacticaEngine.ability_fx(str(v["ability"])))
				actor = i
				hits.clear()
				if not fx.is_empty():
					t = _stage_ability(i, str(v["ability"]), fx, Vector2i(int(v["target"]["x"]), int(v["target"]["y"])), t, where)
					ground = t
					if int(fx["tier"]) >= 3 and randf() < 0.6:
						speaker = [i, "big", maxf(0.0, t - 0.5)]
			"ItemUsed":
				fx = {}
				actor = i
				hits.clear()
				_cue(t, func() -> void: board.play(i, "act"))
				var tile := Vector2i(int(v["target"]["x"]), int(v["target"]["y"]))
				var cast := engine.item_cast(str(v["item"]))
				if cast != "":
					fx = JSON.parse_string(TacticaEngine.ability_fx(cast))
					_sound("scroll" if str(v["item"]).get_slice(".", 1).begins_with("p_") else "potion", t)
					t = _stage_ability(i, cast, fx, tile, t, where)
				ground = t
			"Damaged":
				var n: int = hits.get(i, 0)
				hits[i] = n + 1
				var when := t + n * 0.167
				var crit := bool(v.get("crit", false))
				var down := int(v["hp"]) <= 0
				board.flash(i, when)
				board.gesture(i, "recoil", where[int(v["by"])][0] if where.has(int(v["by"])) else at, when)
				board.hold_hp(i, int(v["hp"]), when)
				_sound("crit" if crit else ("hit_heavy" if down else "hit"), when, 0.0 if fx.is_empty() or not bool(fx.get("magic", false)) else -7.0)
				if v.get("combo") != null:
					var c: Dictionary = JSON.parse_string(TacticaEngine.term("combo", str(v["combo"])))
					board.combo_effect(str(v["combo"]), at, when)
					_sound("combo", when)
					write.call(i, when, str(c["name"]) + "!", Color("ffe680"))
				if crit:
					board.effect("crit", "gold", at, 2, when)
					write.call(i, when, "-%d!" % int(v["amount"]), Color("ffd24a"), true)
				elif int(v["amount"]) > 0:
					write.call(i, when, "-%d" % int(v["amount"]), Color(1, 0.45, 0.4))
				else:
					write.call(i, when, "assorbito", GREY)
				var third := int(u["max_hp"]) / 3
				if not down and int(v["hp"]) < third and int(where[i][1]) >= third and not _hurt_said.has(i):
					_hurt_said[i] = true
					speaker = [i, "hurt", when + 0.5]
				where[i][1] = int(v["hp"])
				length = maxf(length, when + 0.35)
			"Healed":
				board.hold_hp(i, int(v["hp"]), t)
				where[i][1] = int(v["hp"])
				if fx.is_empty():
					board.effect("heal", "life", at, 1, t)
				if int(v["amount"]) > 0:
					write.call(i, t, "+%d" % int(v["amount"]), Color(0.5, 1, 0.55))
				_sound("heal", t, -4.0)
			"Missed":
				write.call(i, t, "mancato", GREY)
				board.gesture(i, "recoil", where[actor][0] if where.has(actor) else at, t)
				_sound("miss", t)
			"Defeated":
				var when := t + maxf(0, int(hits.get(i, 1)) - 1) * 0.167 + 0.12
				board.hold_ko(i, when)
				board.effect("ko", "smoke", at, 2, when)
				write.call(i, when, "KO", UI.BAD)
				_sound("ko", when)
				length = maxf(length, when + 0.6)
				if actor >= 0 and actor != i and int(units[actor]["team"]) != int(u["team"]):
					speaker = [actor, "kill", when + 0.5]
				var friend := _someone(int(u["team"]), i)
				if friend >= 0 and randf() < 0.5:
					speaker = [friend, "ally_down", when + 0.5]
			"Endured":
				board.effect("shield", "gold", at, 2, t + 0.1)
				write.call(i, t + 0.15, "Resiste!", Color("ffd24a"), true)
				_sound("endure", t + 0.1)
			"Reacted":
				# La reazione è un'azione a sé: si aspetta che il colpo finisca.
				t = maxf(t, length) + 0.12
				hits.clear()
				var r: Dictionary = JSON.parse_string(TacticaEngine.term("reflex", str(v["reflex"])))
				write.call(i, t, str(r["name"]) + "!", Color("e0b0ff"))
				board.effect("nova", "arcane", at, 1, t)
				_sound("react", t)
				t += 0.3
				actor = i
				fx = {}
			"Pushed":
				var to := Vector2i(int(v["to"]["x"]), int(v["to"]["y"]))
				board.hold_move(i, t + 0.05, true)
				_sound("push", t)
				board.effect("cloud", "dust", at, 1, t)
				where[i][0] = to
				if int(v["fall"]) > 0:
					board.effect("blunt", "dust", to, 2, t + 0.3)
					board.hold_hp(i, int(v["hp"]), t + 0.3)
					where[i][1] = int(v["hp"])
					write.call(i, t + 0.3, "-%d" % int(v["fall"]), Color(1, 0.6, 0.3))
					_sound("blunt", t + 0.2)
				length = maxf(length, t + 0.5)
			"CtShifted":
				write.call(i, t + 0.1, "iniziativa %+d" % int(v["amount"]), Color("9ff0e0") if int(v["amount"]) > 0 else Color("ffb080"))
			"MpBurned":
				write.call(i, t, "-%d MP" % int(v["amount"]), Color(0.65, 0.55, 1.0))
				_sound("mp", t, -4.0)
			"MpRestored":
				write.call(i, t, "+%d MP" % int(v["amount"]), Color(0.5, 0.75, 1.0))
				_sound("mp", t)
			"TerrainDamage", "FieldDamage", "StatusDamage":
				board.hold_hp(i, int(v["hp"]), t)
				where[i][1] = int(v["hp"])
				if kind == "TerrainDamage":
					board.effect("burst", "fire", at, 1, t)
					_sound("lava", t)
				elif kind == "FieldDamage":
					var look: Array = FIELD_FX.get(str(v["kind"]), ["hit", "steel"])
					board.effect(look[0], look[1], at, 1, t)
					_sound({"Fire": "burn", "Miasma": "poison", "Thorns": "root", "Holy": "holy"}.get(str(v["kind"]), "hit"), t)
				else:
					board.status_effect(str(v["status"]), at, t)
					_sound(str(v["status"]).to_lower(), t, -4.0)
				_cue(t, func() -> void: board.play(i, "hurt", 0.3))
				write.call(i, t, "-%d" % int(v["amount"]), Color("a8f070") if kind == "StatusDamage" else Color(1, 0.6, 0.3))
				t += 0.3
			"StatusApplied":
				var st: Dictionary = JSON.parse_string(TacticaEngine.term("status", str(v["status"])))
				var when := t + 0.22
				board.status_effect(str(v["status"]), at, when)
				_sound(str(v["status"]).to_lower(), when, -3.0)
				write.call(i, when, str(st["name"]), Color("e89cff") if bool(st.get("negative", false)) else Color("8cffd8"))
			"StatusResisted":
				write.call(i, t + 0.15, "resiste", GREY)
				_sound("block", t + 0.15, -6.0)
			"Asleep":
				write.call(i, t, "Zzz", Color(0.6, 0.75, 1.0))
				t += 0.35
			"TurnSkipped":
				t += 0.3
			"Revived":
				board.effect("revive", "holy", at, 1, t)
				write.call(i, t + 0.2, "In piedi!", UI.GOOD)
				_sound("revive", t)
				length = maxf(length, t + 0.9)
			"StatuteViolated":
				write.call(i, t + 0.2, "Sanzione!", Color(1, 0.55, 0.2))
				_sound("statute", t + 0.2)
			"Suspended":
				write.call(i, t + 0.3, "Sospeso!", Color(1, 0.6, 0.2))
				_sound("suspend", t + 0.3)
			"Expelled":
				write.call(i, t + 0.3, "Espulso!", UI.BAD)
				_sound("expel", t + 0.3)
			"LevelUp":
				board.effect("levelup", "gold", at, 1, t + 0.35)
				write.call(i, t + 0.4, "Livello %d!" % int(v["level"]), UI.ACCENT, true)
				_sound("levelup", t + 0.35)
				length = maxf(length, t + 1.0)
			"LootDropped":
				var rar := str(v["rarity"]).to_lower()
				var p := Vector2i(int(v["pos"]["x"]), int(v["pos"]["y"]))
				var rank := maxi(0, Items.RARITY_ORDER.find(rar))
				var when := t + 0.55
				ground = maxf(ground, when)
				board.effect("loot", ["steel", "life", "water", "dark", "fire", "blood"][rank], p, 1 + rank / 2, when)
				write.call(i, when, ["Bottino", "Bottino", "Raro!", "Epico!", "LEGGENDARIO!", "MITICO!"][rank], Items.color(rar), rank >= 4)
				_sound("rare" if rank >= 3 else "loot_drop", when)
				length = maxf(length, when + 0.5)
				if main.autoplay() and main.opts.has("shots") and not shots_taken.has("bottino") \
						and snapshot.get("finished") != true:
					shots_taken["bottino"] = true
					_shot_loot.call_deferred(p)
			"LootPicked":
				var key := str(v["item"])
				write.call(i, t, Items.name_of(key), Items.color_of(key))
				_sound("loot_pick", t)
				t += 0.3
	length = maxf(length, t)
	for k in lines:
		length = maxf(length, float(lines[k]) - 0.1)
	if ground > 0.0 and _pace() > 0.0:
		_cue(ground, _show_ground)
	else:
		_show_ground()
	if int(speaker[0]) >= 0:
		_bark(int(speaker[0]), str(speaker[1]), float(speaker[2]))
	return length + 0.12


## Un'abilità in scena: gesto, cerchio, proiettile, suoni. Restituisce l'istante
## in cui arriva il colpo.
func _stage_ability(unit: int, ability: String, fx: Dictionary, tile: Vector2i, t: float, where: Dictionary) -> float:
	var hit: float = board.cast(unit, ability, tile, int(fx["aoe"]), t)
	var name := str(fx["sound"])
	var magic := bool(fx["magic"])
	var near: bool = not where.has(unit) or (where[unit][0] as Vector2i) != tile
	if bool(fx["leap"]):
		hit = maxf(hit, t + 0.38)
		board.gesture(unit, "leap", tile, hit - 0.375)
		_sound("flight", hit - 0.36, -4.0)
	elif bool(fx["lunge"]) and near:
		for k in int(fx["hits"]):
			board.gesture(unit, "lunge", tile, maxf(0.0, hit - 0.2)) if k == 0 else _cue(hit + k * 0.167 - 0.1, func() -> void: board.play(unit, "act", 0.12))
	_cue(maxf(0.0, hit - 0.4 if magic else hit - 0.2), func() -> void: board.play(unit, "act", 0.6))
	if magic:
		_sound("magic", t, -9.0)
	if str(fx.get("launch", "")) != "":
		_sound(str(fx["launch"]), t + (0.34 if magic else 0.0))
	if name != str(fx.get("launch", "")):
		_sound(name, maxf(t, hit - float(LEAD.get(name, 0.0))))
	return hit


## Un compagno a caso ancora in piedi, diverso da `but`; -1 se non c'è.
func _someone(team: int, but: int) -> int:
	var pool: Array[int] = []
	for u in units:
		if bool(u["active"]) and int(u["team"]) == team and int(u["index"]) != but:
			pool.append(int(u["index"]))
	return pool.pick_random() if not pool.is_empty() else -1


## Battuta in un fumetto, senza esagerare: una ogni quattro secondi al massimo.
func _bark(unit: int, moment: String, delay := 0.0, always := false) -> void:
	if unit < 0 or unit >= units.size() or (not always and _clock + delay - _last_bark < 4.0):
		return
	var text := engine.bark(unit, moment, randi() % 97)
	if text == "":
		return
	_last_bark = _clock + delay
	board.say(unit, text, delay, 2.2 + text.length() * 0.03)
	_sound("bark", delay)
	_cue(delay, func() -> void: _log_line("[color=#9395a2]%s:[/color] «%s»" % [units[unit]["name"], text]))


## Apertura: il presagio su un nastro, la nemesi o due contendenti che si parlano.
func _opening() -> void:
	if int(snapshot.get("turn", 0)) > 3:
		return
	if not _omen.is_empty():
		_banner(str(_omen["name"]), str(_omen["text"]))
	var foe := int(nemesis.get("unit", -1))
	if foe >= 0:
		_bark(foe, "return", 0.8, true)
		_log_line("[color=#f66]%s[/color]" % nemesis.get("text", ""))
	else:
		_bark(_someone(1 - my_team, -1), "start", 0.8, true)
	_bark(_someone(my_team, -1), "start", 3.4, true)


## Nastro in alto sulla mappa, che dopo qualche secondo se ne va.
func _banner(title: String, text: String) -> void:
	var box := UI.vbox(2)
	var head := UI.label(title, 0, UI.ACCENT)
	head.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
	box.add_child(head)
	var body := UI.label(text, 11)
	body.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
	body.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	body.custom_minimum_size = Vector2(300, 0)
	box.add_child(body)
	_banner_box = UI.panel(box, 0)
	_banner_box.mouse_filter = Control.MOUSE_FILTER_IGNORE
	add_child(_banner_box)
	# La scena può non avere ancora le sue misure: si centra sulla mappa, a
	# partire dallo schermo, quando il riquadro conosce le proprie.
	var box_ref := _banner_box
	var place := func() -> void:
		var view := get_viewport_rect().size
		var mid := LEFT_W + (view.x - LEFT_W - RIGHT_W) / 2.0
		box_ref.position = Vector2(roundf(mid - box_ref.size.x / 2.0), TOP_H + 34)
	box_ref.resized.connect(place)
	box_ref.reset_size()
	place.call()
	get_tree().create_timer(5.0).timeout.connect(func() -> void:
		if is_instance_valid(box_ref):
			box_ref.queue_free())


## I prossimi turni in una striscia in alto a sinistra sulla mappa.
func _draw_order() -> void:
	if _order.is_empty() or ended or _panels.size() < 2:
		return
	var at := Vector2(_panels[1].position.x + _panels[1].size.x + 5, _panels[0].position.y + _panels[0].size.y + 4)
	for k in _order.size():
		var i := _order[k]
		if i >= units.size():
			continue
		var u: Dictionary = units[i]
		var sz := Vector2(24, 26) if k == 0 else Vector2(20, 22)
		var r := Rect2(at, sz)
		_hud.draw_rect(r, Color("140e24"))
		_hud.draw_rect(r.grow(-1), UI.ACCENT if k == 0 else (UI.TEAM_COLORS[int(u["team"])] as Color).darkened(0.1))
		_hud.draw_rect(r.grow(-2), Color("2a2448") if int(u["team"]) == 0 else Color("4a1f30"))
		var src := Sprites.region(str(u["class"]), int(u["team"]), str(u["name"]), "front_idle0", str(u.get("people", "human")))
		var cut := sz - Vector2(4, 4)
		_hud.draw_texture_rect_region(Sprites.atlas(), Rect2(at + Vector2(2, 2), cut),
			Rect2(src.position + Vector2(16 - cut.x / 2.0, 3), cut))
		at.x += sz.x + 2


func _after_change() -> void:
	if bool(snapshot.get("finished", false)):
		if not online:
			_show_end_local()
		return
	if my_turn():
		# All'inizio del proprio turno (e dopo aver agito, se non ci si è mossi)
		# le caselle raggiungibili compaiono subito.
		if not main.autoplay() and not bool(snapshot["moved"]) and mode in ["idle", ""]:
			_set_mode("move")
		_autoplay_tick()
	elif not online:
		await get_tree().create_timer(0.25 if _pace() > 0.0 else 0.02).timeout
		if not ended and not my_turn():
			_ai_step()
	elif not my_turn():
		_rebuild_actions()


func _autoplay_tick() -> void:
	if not main.autoplay() or ended:
		return
	if main.opts.has("test-mouse"):
		# Durante la prova del mouse la partita automatica resta ferma.
		if not shots_taken.has("mouse"):
			shots_taken["mouse"] = true
			await _test_mouse()
		return
	if main.opts.has("test-view"):
		await _test_view()
		return
	if main.opts.has("test-panel"):
		await _test_panel()
		return
	if main.opts.has("test-reconnect") and my_actions == 4 and not shots_taken.has("caduta"):
		# La rete cade durante il proprio turno; poi la partita continua da sola.
		shots_taken["caduta"] = int(snapshot["turn"])
		Net.ws_drop()
		await main.shot("connessione_persa")
		return
	if not shots_taken.has("inizio") and not main.opts.has("film"):
		shots_taken["inizio"] = true
		await get_tree().create_timer(0.3).timeout
		# Mostra le informazioni di una casella, come al passaggio del mouse.
		board.hover = Vector2i(board.w / 2, board.h / 2)
		_show_tile(board.hover)
		await get_tree().process_frame
		await main.shot("battaglia_inizio")
		if main.opts.has("shots") and not bool(snapshot["moved"]):
			_set_mode("move")
			await get_tree().process_frame
			await get_tree().process_frame
			await main.shot("battaglia_movimento")
			_set_mode("idle")
		if main.opts.has("shots"):
			# Dimostrazione della telecamera: rotazione, inclinazione, zoom.
			board.rotate_by(90.0, false)
			board.tilt_by(18.0)
			await get_tree().create_timer(0.2).timeout
			await main.shot("battaglia_ruotata")
			board.zoom_by(1.0)
			await get_tree().create_timer(0.6).timeout
			await main.shot("battaglia_zoom")
			_fit_board()
			board.reset_view()
			await get_tree().create_timer(0.6).timeout
	await get_tree().create_timer(0.05).timeout
	if not my_turn() or busy:
		return
	var next := engine.ai_next_json()
	var parsed: Variant = JSON.parse_string(next)
	# Mostra una volta l'anteprima di un'abilità prima di usarla.
	if not shots_taken.has("anteprima") and parsed is Dictionary and parsed.has("Act"):
		shots_taken["anteprima"] = true
		var act: Dictionary = parsed["Act"]
		var key := _ability_key(str(act["ability"]))
		var t := Vector2i(int(act["target"]["x"]), int(act["target"]["y"]))
		_set_mode("ability", key)
		board.hover = t
		_preview(t)
		await get_tree().process_frame
		await get_tree().process_frame
		await main.shot("battaglia_anteprima")
	if my_actions == 30 and not shots_taken.has("meta"):
		shots_taken["meta"] = true
		await main.shot("battaglia_meta")
	_send(next)


## Le azioni JSON usano i nomi delle varianti Rust ("AimedShot"); i pulsanti le chiavi ("aimed_shot").
func _ability_key(variant: String) -> String:
	for ab in JSON.parse_string(engine.abilities_json(_active())):
		if str(ab["key"]).replace("_", "") == variant.to_lower():
			return str(ab["key"])
	return ""


# ------------------------------------------------------------------ server

## Connessione caduta: la partita sul server aspetta, qui si riprova a entrare.
func _on_ws_closed() -> void:
	if ended:
		return
	if not _offline:
		_offline = true
		_retries = 0
		busy = true
		_set_mode("idle")
		_rebuild_actions()
		_log_line("[color=#f66]Connessione persa[/color]")
	_retries += 1
	_show_overlay("[font_size=30][b]Connessione persa[/b][/font_size]\nLa partita ti aspetta: provo a rientrare...\n[color=#999]Tentativo %d[/color]" % _retries,
		[["Torna al menu", func() -> void: main.show_menu()]])
	await get_tree().create_timer(RETRY_SECS if _retries > 1 else 0.5).timeout
	if is_inside_tree() and _offline and not ended:
		Net.ws_connect()


## Rientrati: si riparte dallo stato attuale della partita.
func _resume(raw: String) -> void:
	if shots_taken.has("caduta"):
		printerr("RIENTRO turno %d -> %d, tentativi %d" % [shots_taken["caduta"],
			int(JSON.parse_string(raw)["snapshot"]["turn"]), _retries])
	_offline = false
	busy = false
	engine.set_snapshot_from_message(raw)
	_close_overlay()
	_log_line("[color=#7f7]Di nuovo in partita[/color]")
	refresh()
	_after_change()


## La partita non è più raggiungibile da qui: si può solo tornare al menu.
func _leave_battle(title: String, text: String) -> void:
	ended = true
	_offline = false
	_rebuild_actions()
	_show_overlay("[font_size=30][b]%s[/b][/font_size]\n%s" % [title, text],
		[["Torna al menu", func() -> void: main.show_menu()]])
	if main.autoplay():
		await main.shot("partita_lasciata")
		main.finish(0, "partita lasciata: " + title)


func _on_ws(msg: Dictionary, raw: String) -> void:
	match str(msg.get("type", "")):
		"welcome":
			if _offline and not bool(msg.get("in_match", false)):
				_leave_battle("Partita conclusa", "Questa partita non è più in corso. Se è finita mentre eri scollegato, trovi l'esito in Statistiche, «Le mie partite».")
		"matched":
			_inbox.clear()
			_cues.clear()
			_scene_end = _clock
			_resume(raw)
		"replaced":
			_leave_battle("Partita ripresa altrove", "Il tuo account è rientrato in questa partita da un'altra finestra o da un altro computer.")
		"update":
			if _clock < _scene_end or not _inbox.is_empty():
				# Se resta indietro di molto, la scena in corso si accorcia.
				_inbox.append([msg, raw])
				if _inbox.size() > 5:
					_scene_end = minf(_scene_end, _clock + 0.2)
			else:
				_apply_update(msg, raw)
		"error":
			if _offline:
				return
			busy = false
			_log_line("[color=#f66]%s[/color]" % msg.get("message", "errore"))
			_rebuild_actions()
			if main.autoplay():
				_autoplay_tick()
		"ended":
			if _clock < _scene_end or not _inbox.is_empty():
				_inbox.append([msg, raw])
			else:
				_show_end_online(msg)


func _show_end_online(msg: Dictionary) -> void:
	ended = true
	_offline = false
	Sfx.jingle("victory" if str(msg["result"]) == "win" else "defeat")
	_rebuild_actions()
	var result := str(msg["result"])
	var title: String = str({"win": "Vittoria", "loss": "Sconfitta", "draw": "Pareggio"}.get(result, result))
	var lines: Array[String] = []
	lines.append("[font_size=30][b]%s[/b][/font_size]" % title)
	if int(msg["elo_before"]) != int(msg["elo_after"]):
		lines.append("ELO %d → %d" % [int(msg["elo_before"]), int(msg["elo_after"])])
	if msg.get("season_after") != null:
		lines.append("Punteggio stagionale %d → %d" % [int(msg["season_before"]), int(msg["season_after"])])
	lines.append("Monete +%d" % int(msg["coins"]))
	if int(msg.get("clan_points", 0)) > 0:
		lines.append("[color=#8cf]Punti clan +%d[/color]" % int(msg["clan_points"]))
	var found: Array = msg.get("loot", [])
	if not found.is_empty():
		lines.append("[b]Bottino raccolto:[/b]")
		for it in found:
			Net.items[str(it["key"])] = it
			lines.append("   " + Items.bb_name(str(it["key"])))
	var mats: Array[String] = []
	for m in msg.get("materials", []):
		mats.append("%s ×%d" % [m["name"], int(m["qty"])])
	if not mats.is_empty():
		lines.append("[b]Materiali:[/b] " + ", ".join(mats))
	for n in msg.get("news", []):
		lines.append("[color=#f96]%s[/color]" % n)
	lines.append("")
	for r in msg["rewards"]:
		var lv := ""
		if int(r["level_after"]) > int(r["level_before"]):
			lv = "  [color=#fc6]Lv %d → %d[/color]" % [int(r["level_before"]), int(r["level_after"])]
		lines.append("[b]%s[/b]  EXP +%d%s" % [r["name"], int(r["xp"]), lv])
		for g in r["rp"]:
			var star := "  [color=#fc6]★ padroneggiata![/color]" if bool(g["mastered_now"]) else ""
			lines.append("    %s  +%d RP (%d/%d)%s" % [g["name"], int(g["gained"]), int(g["rp"]), int(g["master_rp"]), star])
		var job: Variant = r.get("job")
		if job is Dictionary:
			var up := ""
			if int(job["rank"]) > int(job["rank_before"]):
				up = "  [color=#fc6]grado %d![/color]" % int(job["rank"])
			lines.append("    Maestria %s +%d%s" % [job["name"], int(job["gained"]), up])
			for what in job.get("unlocked", []):
				lines.append("      [color=#fc6]★ %s[/color]" % what)
	_show_overlay("\n".join(lines), [["Torna al menu", func() -> void: main.show_menu()]])
	if main.autoplay():
		await main.shot("battaglia_fine")
		var names: Array[String] = []
		for it in found:
			names.append("%s (%s)" % [it["name"], it["rarity"]])
		var summary := "risultato=%s monete=%d bottino=%s premi=%d" % [
			result, int(msg["coins"]), "; ".join(names) if not names.is_empty() else "-", msg["rewards"].size()]
		main.autoplay_after_battle(summary)


func _show_end_local() -> void:
	if ended:
		return
	ended = true
	var lw: Variant = snapshot.get("winner")
	Sfx.jingle("victory" if lw != null and int(lw) == my_team else "defeat")
	_rebuild_actions()
	var w: Variant = snapshot.get("winner")
	var title := "Pareggio" if w == null else ("Vittoria" if int(w) == my_team else "Sconfitta")
	var buttons := [["Nuova schermaglia", func() -> void: main.start_local_battle()]]
	if Net.token != "":
		buttons.append(["Torna al menu", func() -> void: main.show_menu()])
	else:
		buttons.append(["Accesso", func() -> void: main.show_login()])
	var text := "[font_size=30][b]%s[/b][/font_size]\nTurni: %d" % [title, int(snapshot["turn"])]
	var mine: Array[String] = []
	for pk in snapshot.get("picked", []):
		if int(units[int(pk[0])]["team"]) == my_team:
			mine.append("   " + Items.bb_name(str(pk[1])))
	if not mine.is_empty():
		text += "\n\n[b]Bottino raccolto[/b] (schermaglia: non si conserva)\n" + "\n".join(mine)
	_show_overlay(text, buttons)
	if main.autoplay():
		await main.shot("schermaglia_fine")
		main.finish(0, "schermaglia %s turni=%d hash=%d" % [title, int(snapshot["turn"]), engine.state_hash()])


func _close_overlay() -> void:
	for n in [_overlay, _dim]:
		if n != null:
			n.queue_free()
	_overlay = null
	_dim = null


func _show_overlay(bbcode: String, buttons: Array) -> void:
	_close_overlay()
	var dim := ColorRect.new()
	_dim = dim
	dim.color = Color(0, 0, 0, 0.55)
	UI.full_rect(dim)
	add_child(dim)
	var center := CenterContainer.new()
	UI.full_rect(center)
	add_child(center)
	var box := UI.vbox(10)
	var t := RichTextLabel.new()
	t.bbcode_enabled = true
	t.fit_content = true
	t.custom_minimum_size = Vector2(400, 0)
	t.text = bbcode
	box.add_child(t)
	var row := UI.hbox()
	for b in buttons:
		row.add_child(UI.button(b[0], b[1]))
	box.add_child(row)
	center.add_child(UI.panel(box, 20))
	_overlay = center


## Prova del mouse (`--test-mouse`): passa sopra una casella raggiungibile e
## clicca, con eventi veri spinti nella finestra, e controlla che il gioco li veda.
func _test_mouse() -> void:
	await get_tree().create_timer(0.5).timeout
	_set_mode("move")
	var a := _active()
	var dest := Vector2i(-1, -1)
	var k := 1.0
	# Una casella raggiungibile e visibile (non coperta da colonne più alte).
	for p in reach:
		if p != Vector2i(int(units[a]["x"]), int(units[a]["y"])) \
				and board.pick(board.screen_of(board.tile_top(p))) == p:
			dest = p
			break
	var local := board.screen_of(board.tile_top(dest)) * k
	var global := get_global_transform() * local
	var mv := InputEventMouseMotion.new()
	mv.position = global
	mv.global_position = global
	get_viewport().push_input(mv, true)
	await get_tree().process_frame
	var hover_ok := board.hover == dest
	var click := InputEventMouseButton.new()
	click.button_index = MOUSE_BUTTON_LEFT
	click.pressed = true
	click.position = global
	click.global_position = global
	get_viewport().push_input(click, true)
	for _i in 30:
		await get_tree().create_timer(0.1).timeout
		if bool(snapshot["moved"]):
			break
	var moved := bool(snapshot["moved"]) and Vector2i(int(units[a]["x"]), int(units[a]["y"])) == dest
	main.finish(0 if hover_ok and moved else 1, "MOUSE casella=%s passaggio=%s clic=%s (raggiungibili %d, mio turno %s, occupato %s, modo %s, attiva %d)" % [
		dest, hover_ok, moved, reach.size(), my_turn(), busy, mode, _active()])


## Centro di un elemento dell'interfaccia, se è tutto dentro lo schermo.
func _on_screen(c: Control) -> bool:
	return get_viewport_rect().encloses(c.get_global_rect())


func _click(at: Vector2) -> void:
	for down in [true, false]:
		var ev := InputEventMouseButton.new()
		ev.button_index = MOUSE_BUTTON_LEFT
		ev.pressed = down
		ev.position = at
		ev.global_position = at
		get_viewport().push_input(ev, true)
		await get_tree().process_frame


func _footer_button(text: String) -> Button:
	for b in _footer.find_children("*", "Button", true, false):
		if (b as Button).text == text:
			return b
	return null


## Prova del pannello (`--test-panel`): per i primi turni chiude il turno con
## clic veri su «Fine turno» e su una direzione, senza essersi mossi né aver
## agito, anche con molte abilità e una scheda lunga. Esce con 0 se ci riesce.
func _test_panel() -> void:
	var turn := int(snapshot["turn"])
	var tries := int(shots_taken.get("panel", 0))
	if tries >= 8:
		main.finish(0, "PANNELLO %d turni chiusi con il mouse" % tries)
		return
	shots_taken["panel"] = tries + 1
	if tries % 2 == 1:
		# Caso peggiore: borsa piena, tante abilità, status e sanzioni.
		for i in 10:
			_actions.add_child(UI.button("Abilità in più %d" % i, func() -> void: pass))
		_card.text += "\nVeleno (3), Lentezza (2), Silenzio (2), Zavorra (1)\nTua unità\nSanzioni: 1"
	for step in ["Fine turno", ["Nord", "Est", "Sud", "Ovest"][tries % 4]]:
		await get_tree().process_frame
		await get_tree().process_frame
		var b := _footer_button(step)
		if b == null or not _on_screen(b):
			main.finish(1, "PANNELLO «%s» non raggiungibile: %s su schermo %s" % [
				step, b.get_global_rect() if b != null else "assente", get_viewport_rect().size])
			return
		if step == "Fine turno":
			await main.shot("pannello_%d" % tries)
		await _click(b.get_global_rect().get_center())
	await get_tree().process_frame
	if int(snapshot["turn"]) == turn:
		main.finish(1, "PANNELLO il turno %d non si è chiuso" % turn)


func _board_image() -> Image:
	for _i in 2:
		await main.drawn()
	return _vp.get_texture().get_image()


## Quanti pixel cambiano fra due immagini in un rettangolo.
func _changed(a: Image, b: Image, r: Rect2i) -> int:
	r = r.intersection(Rect2i(Vector2i.ZERO, a.get_size()))
	var n := 0
	for y in range(r.position.y, r.end.y):
		for x in range(r.position.x, r.end.x):
			var p := a.get_pixel(x, y)
			var q := b.get_pixel(x, y)
			if absf(p.r - q.r) + absf(p.g - q.g) + absf(p.b - q.b) > 0.12:
				n += 1
	return n


## Prova della leggibilità (`--test-view`), sui pixel disegnati davvero: si
## confronta la scena con e senza un elemento, e quel che cambia è ciò che si
## vede. Il termine di paragone è la stessa scena senza decorazioni.
func _test_view() -> void:
	await get_tree().create_timer(0.4).timeout
	_set_mode("move")
	board.active = -1
	await get_tree().create_timer(0.8).timeout  # Il tempo di sfumare la vegetazione.
	board.set_process(false)
	await main.shot("vista_%s" % str(main.opts.get("seed", "")))
	var shown := []  # [con decorazioni, senza]: [caselle visibili, pixel delle unità]
	for decor in [true, false]:
		board._decor.visible = decor
		var full := await _board_image()
		board._overlay.visible = false
		var plain := await _board_image()
		board._overlay.visible = true
		for i in board._nodes:
			(board._nodes[i]["sprite"] as Node3D).visible = false
			(board._nodes[i]["ghost"] as Node3D).visible = false
		var empty := await _board_image()
		for i in board._nodes:
			(board._nodes[i]["sprite"] as Node3D).visible = true
			(board._nodes[i]["ghost"] as Node3D).visible = false
		var cells := {}
		for p in reach:
			if str(board.tiles[p.y * board.w + p.x]["terrain"]) in ["Water", "Lava"]:
				continue  # Animate: cambiano da sole.
			var c := Vector2i(board.screen_of(board.tile_top(p)))
			cells[p] = _changed(full, plain, Rect2i(c - Vector2i(9, 4), Vector2i(19, 9)))
		var bodies := {}
		for i in board._nodes:
			var head := board.screen_of((board._nodes[i]["pos"] as Vector3) + Vector3(0, 1.6, 0))
			var feet := board.screen_of(board._nodes[i]["pos"] as Vector3)
			var half := (feet.y - head.y) * 0.6
			bodies[i] = _changed(full, empty, Rect2i(int(feet.x - half), int(head.y), int(half * 2), int(feet.y - head.y)))
		shown.append([cells, bodies])
	var seen := 0
	var total := 0
	for p in shown[1][0]:
		if shown[1][0][p] >= 60:  # Le caselle dietro una parete non contano.
			total += 1
			seen += int(shown[0][0][p] >= shown[1][0][p] * 0.6)
	var worst := 1.0
	var mean := 0.0
	for i in shown[1][1]:
		if shown[1][1][i] < 40:
			continue  # Dietro una parete del terreno: la vegetazione non c'entra.
		var k: float = minf(1.0, shown[0][1][i] / maxf(1.0, shown[1][1][i]))
		worst = minf(worst, k)
		mean += k / shown[1][1].size()
	var ok := seen >= total * 0.95 and worst >= 0.75
	main.finish(0 if ok else 1, "VISTA %s caselle visibili %d/%d, unità in media %d%%, la più coperta %d%%" % [
		engine.biome_name(), seen, total, int(mean * 100), int(worst * 100)])
