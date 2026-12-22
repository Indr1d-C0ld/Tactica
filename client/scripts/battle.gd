extends Control
## Schermata di battaglia: online (il server decide) o schermaglia locale.
##
## Il motore Rust (`TacticaEngine`) fornisce caselle raggiungibili, bersagli,
## anteprime e suggerimenti; in locale risolve anche le azioni.

const Sprites := preload("res://scripts/sprites.gd")
const UI := preload("res://scripts/ui.gd")
const Board3D := preload("res://scripts/board3d.gd")
const Items := preload("res://scripts/items.gd")
const DIR_NAMES := [["N", "Nord"], ["E", "Est"], ["S", "Sud"], ["W", "Ovest"]]
const ANNOUNCE := {
	"Damaged": [Color(1, 0.45, 0.4), "-%d"],
	"Healed": [Color(0.5, 1, 0.55), "+%d"],
	"TerrainDamage": [Color(1, 0.6, 0.3), "-%d"],
}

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
	engine = TacticaEngine.new()
	engine.set_snapshot_from_message(raw)


func setup_local(seed: int) -> void:
	online = false
	my_team = 0
	opponent = "IA locale"
	var a := TacticaEngine.demo_party_json(0, 3)
	var b := TacticaEngine.demo_party_json(1, 3)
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
	_hud = Control.new()
	_hud.mouse_filter = Control.MOUSE_FILTER_IGNORE
	UI.full_rect(_hud)
	_hud.draw.connect(func() -> void: board.draw_hud(_hud, 1.0, _hud.get_theme_default_font()))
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


func _process(_delta: float) -> void:
	if _hud != null:
		_hud.queue_redraw()


func refresh() -> void:
	snapshot = JSON.parse_string(engine.snapshot_json())
	units = JSON.parse_string(engine.units_view_json())
	board.active = _active()
	var obj: Variant = snapshot.get("objective")
	board.champion = int(obj["Champion"]) if obj is Dictionary and obj.has("Champion") else -1
	board.units = units
	board.loot = snapshot.get("loot", [])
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
	_show_card(_active())
	_rebuild_actions()


func _active() -> int:
	var a: Variant = snapshot.get("active")
	return -1 if a == null else int(a)


func my_turn() -> bool:
	var a := _active()
	if ended or bool(snapshot.get("finished", false)) or a < 0:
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
		_card.text += "[cell padding=0,0,8,0][color=#9395a2]%s[/color][/cell][cell padding=0,0,22,0]%s[/cell]" % c
	_card.text += "[/table]"
	var sts: Array[String] = []
	for status in u.get("statuses", []):
		sts.append("[color=%s]%s (%d)[/color]" % ["#f9a" if bool(status["negative"]) else "#9fc", status["name"], int(status["turns"])])
	if not sts.is_empty():
		_card.text += "\n" + ", ".join(sts)
	if not mine.is_empty() and int(u["team"]) == my_team:
		_card.text += "\n[color=#9cf]%s[/color]" % ("Tua unità" if mine.has(i) else "Unità di un alleato")
	if int(u["penalties"]) > 0:
		_card.text += "\n[color=#f96]Sanzioni: %d[/color]" % int(u["penalties"])


## Terreno di una casella (per il suono dei passi).
func _terrain_at(p: Vector2i) -> String:
	if p.x < 0 or p.y < 0 or p.x >= board.w or p.y >= board.h:
		return "Grass"
	return str(board.tiles[p.y * board.w + p.x]["terrain"])


## Suono di un consumabile: si lancia, si legge o si beve.
func _item_sound(key: String) -> String:
	var code := key.get_slice(".", 1)
	if code in ["bomba", "gelo", "tossina", "sonno", "piombo"]:
		return "throw"
	if code.begins_with("p_"):
		return "scroll"
	if code == "piuma":
		return "flight"
	return "potion"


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
			if ab.get("status") != null:
				b.tooltip_text += "\nEffetto: " + str(ab["status"])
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
			parts.append("[color=%s]%s -%d (%d%%)%s[/color]%s" % [col, who, int(o["amount"]), int(o["hit"]), ko, extra])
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
	refresh()
	_announce(res, raw)
	_after_change()


func _ai_step() -> void:
	_send(engine.ai_next_json())


func _announce(msg: Dictionary, raw: String) -> void:
	for line in engine.describe_message_events(raw):
		_log_line(line)
	for e in msg.get("events", []):
		if not (e is Dictionary) or e.is_empty():
			continue
		var kind: String = e.keys()[0]
		var v: Variant = e[kind]
		if not (v is Dictionary) or not v.has("unit"):
			continue
		var u: Dictionary = units[int(v["unit"])]
		var at := Vector2i(int(u["x"]), int(u["y"]))
		if kind == "AbilityUsed":
			board.play(int(v["unit"]), "act")
			var fx: Dictionary = JSON.parse_string(TacticaEngine.ability_fx(str(v["ability"])))
			if not fx.is_empty():
				var t := Vector2i(int(v["target"]["x"]), int(v["target"]["y"]))
				board.cast(int(v["unit"]), str(fx["fx"]), bool(fx["projectile"]), t, int(fx["aoe"]))
				if fx.has("sound"):
					Sfx.play(str(fx["sound"]))
				else:
					Sfx.play_fx(str(fx["fx"]))
		elif kind == "Damaged" or kind == "TerrainDamage":
			board.play(int(v["unit"]), "hurt", 0.3)
		if kind == "Damaged":
			# Colpo che abbatte: più pesante.
			Sfx.play("hit_heavy" if int(v["hp"]) == 0 else "hit")
		elif kind == "TerrainDamage":
			Sfx.play("lava")
		elif kind == "Moved":
			Sfx.step(_terrain_at(Vector2i(int(v["to"]["x"]), int(v["to"]["y"]))))
		elif kind == "TurnStarted" and mine.has(int(v["unit"])):
			Sfx.play("turn")
		elif kind == "Suspended":
			board.add_float(at, "Sospeso!", Color(1, 0.6, 0.2))
			Sfx.play("suspend")
		elif kind == "Expelled":
			board.add_float(at, "Espulso!", UI.BAD)
			Sfx.play("expel")
		if ANNOUNCE.has(kind) and int(v.get("amount", 1)) == 0:
			pass
		elif ANNOUNCE.has(kind):
			board.add_float(at, ANNOUNCE[kind][1] % int(v["amount"]), ANNOUNCE[kind][0])
		elif kind == "Missed":
			board.add_float(at, "mancato", Color(0.8, 0.8, 0.8))
			Sfx.play("miss")
		elif kind == "StatuteViolated":
			board.add_float(at, "Sanzione!", Color(1, 0.55, 0.2))
			Sfx.play("statute")
		elif kind == "LevelUp":
			board.add_float(at, "Livello %d!" % int(v["level"]), UI.ACCENT)
			Sfx.play("levelup")
		elif kind == "Defeated":
			board.add_float(at, "KO", UI.BAD)
			Sfx.play("ko")
		elif kind == "ItemUsed":
			board.play(int(v["unit"]), "act")
			Sfx.play(_item_sound(str(v["item"])))
		elif kind == "Revived":
			board.effect("heal", at)
			board.add_float(at, "In piedi!", UI.GOOD)
			Sfx.play("revive")
		elif kind == "MpRestored":
			board.effect("buff", at)
			board.add_float(at, "+%d MP" % int(v["amount"]), Color(0.5, 0.75, 1.0))
			Sfx.play("mp")
		elif kind == "LootDropped":
			var rar := str(v["rarity"]).to_lower()
			board.add_float(at, "Bottino!", Items.color(rar))
			board.effect("buff", at, 0.4)
			Sfx.play("loot_drop")
			if main.autoplay() and main.opts.has("shots") and not shots_taken.has("bottino") \
					and snapshot.get("finished") != true:
				shots_taken["bottino"] = true
				_shot_loot.call_deferred(at)
		elif kind == "LootPicked":
			var key := str(v["item"])
			board.add_float(at, Items.name_of(key), Items.color_of(key))
			Sfx.play("loot_pick")
		elif kind == "StatusApplied":
			var neg := str(v["status"]) in ["Poison", "Sleep", "Silence", "Slow", "Root", "Burden"]
			Sfx.play(str(v["status"]).to_lower())
			board.effect("debuff" if neg else "buff", at)
			board.add_float(at, _status_name(str(v["status"])), Color(0.85, 0.55, 1.0) if neg else Color(0.5, 1.0, 0.85))
		elif kind == "StatusResisted":
			board.add_float(at, "resiste", Color(0.8, 0.8, 0.8))
			Sfx.play("block", -6.0)
		elif kind == "Asleep":
			board.add_float(at, "Zzz", Color(0.6, 0.75, 1.0))
		elif kind == "StatusDamage":
			board.add_float(at, "-%d" % int(v["amount"]), Color(0.6, 0.95, 0.4))
			board.effect("poison", at)
			Sfx.play("poison", -6.0)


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
		await get_tree().create_timer(0.3 if not main.autoplay() else 0.02).timeout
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
	if not shots_taken.has("inizio"):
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
const STATUS_NAMES := {"Burden": "Zavorra", "Flight": "Volo", "Poison": "Veleno", "Sleep": "Sonno", "Silence": "Silenzio", "Slow": "Lentezza",
	"Root": "Radici", "Haste": "Rapidità", "Aegis": "Egida", "Regen": "Rigenerazione"}


func _status_name(variant: String) -> String:
	return STATUS_NAMES.get(variant, variant)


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
			_resume(raw)
		"replaced":
			_leave_battle("Partita ripresa altrove", "Il tuo account è rientrato in questa partita da un'altra finestra o da un altro computer.")
		"update":
			engine.set_snapshot_from_message(raw)
			busy = false
			refresh()
			_announce(msg, raw)
			_tutorial_events(msg)
			_after_change()
		"error":
			if _offline:
				return
			busy = false
			_log_line("[color=#f66]%s[/color]" % msg.get("message", "errore"))
			_rebuild_actions()
			if main.autoplay():
				_autoplay_tick()
		"ended":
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
	lines.append("")
	for r in msg["rewards"]:
		var lv := ""
		if int(r["level_after"]) > int(r["level_before"]):
			lv = "  [color=#fc6]Lv %d → %d[/color]" % [int(r["level_before"]), int(r["level_after"])]
		lines.append("[b]%s[/b]  EXP +%d%s" % [r["name"], int(r["xp"]), lv])
		for g in r["rp"]:
			var star := "  [color=#fc6]★ padroneggiata![/color]" if bool(g["mastered_now"]) else ""
			lines.append("    %s  +%d RP (%d/%d)%s" % [g["name"], int(g["gained"]), int(g["rp"]), int(g["master_rp"]), star])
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
		await RenderingServer.frame_post_draw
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
