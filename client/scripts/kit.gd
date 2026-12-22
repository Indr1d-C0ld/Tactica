extends RefCounted
## Pezzi d'interfaccia condivisi da roster, bottega e mercato: schede a
## pulsanti, griglie di icone, schede degli oggetti, costi, conferme.

const UI := preload("res://scripts/ui.gd")
const Items := preload("res://scripts/items.gd")
const Sprites := preload("res://scripts/sprites.gd")
const Glyphs := preload("res://scripts/glyphs.gd")

const SLOTS := [["weapon", "Arma"], ["armor", "Armatura"], ["head", "Copricapo"], ["accessory", "Accessorio"]]


## Fila di pulsanti di cui uno è scelto. `list`: [[testo, valore], ...].
static func seg(list: Array, current: Variant, on_pick: Callable, small := false) -> HFlowContainer:
	var row := HFlowContainer.new()
	row.add_theme_constant_override("h_separation", 4)
	row.add_theme_constant_override("v_separation", 4)
	for it in list:
		var value: Variant = it[1]
		var b := UI.button(str(it[0]), func() -> void: on_pick.call(value))
		b.toggle_mode = true
		b.set_pressed_no_signal(value == current)
		if value == current:
			b.add_theme_color_override("font_color", UI.ACCENT)
			b.add_theme_color_override("font_pressed_color", UI.ACCENT)
			b.add_theme_color_override("font_hover_pressed_color", UI.ACCENT)
		if small:
			UI.make_small(b)
		row.add_child(b)
	return row


## Testo ricco che cresce col contenuto.
static func rich(bb: String, width := 0, small := false) -> RichTextLabel:
	var t := RichTextLabel.new()
	t.bbcode_enabled = true
	t.fit_content = true
	t.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	if width > 0:
		t.custom_minimum_size = Vector2(width, 0)
	if small:
		UI.make_small(t)
	t.text = bb
	return t


## Didascalia che va a capo.
static func note(text: String, color := UI.MUTED) -> Label:
	var l := UI.label(text, 11, color)
	l.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	l.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	return l


static func title(text: String) -> Label:
	return UI.label(text, 0, UI.ACCENT)


## Icona di un bene qualsiasi: `icon` è il nome nell'atlante, `rarity` la cornice.
static func icon_frame(icon: String, rarity: String, qty := 1, tip := "", picked := false) -> Control:
	var p := PanelContainer.new()
	var sb := StyleBoxFlat.new()
	var c := Items.color(rarity)
	sb.bg_color = Color("1a1636") if rarity == "common" else c.darkened(0.78)
	sb.border_color = Color.WHITE if picked else c.darkened(0.15)
	sb.set_border_width_all(2)
	p.add_theme_stylebox_override("panel", sb)
	var tr := TextureRect.new()
	tr.texture = Items.icon(icon)
	tr.custom_minimum_size = Vector2(32, 32)
	tr.stretch_mode = TextureRect.STRETCH_KEEP_ASPECT_CENTERED
	tr.texture_filter = CanvasItem.TEXTURE_FILTER_NEAREST
	tr.mouse_filter = Control.MOUSE_FILTER_IGNORE
	p.add_child(tr)
	if qty > 1:
		var q := UI.label(str(qty), 11)
		q.add_theme_color_override("font_outline_color", Color("0b0a1a"))
		q.add_theme_constant_override("outline_size", 3)
		q.size_flags_horizontal = Control.SIZE_SHRINK_END
		q.size_flags_vertical = Control.SIZE_SHRINK_END
		q.mouse_filter = Control.MOUSE_FILTER_IGNORE
		p.add_child(q)
	p.tooltip_text = tip
	p.size_flags_vertical = Control.SIZE_SHRINK_CENTER
	p.size_flags_horizontal = Control.SIZE_SHRINK_BEGIN
	return p


## La stessa icona, da cliccare.
static func icon_button(icon: String, rarity: String, qty: int, tip: String, picked: bool, action: Callable) -> Control:
	var p := icon_frame(icon, rarity, qty, tip, picked)
	p.mouse_default_cursor_shape = Control.CURSOR_POINTING_HAND
	p.gui_input.connect(func(e: InputEvent) -> void:
		if e is InputEventMouseButton and e.pressed and e.button_index == MOUSE_BUTTON_LEFT:
			Sfx.play("ui_click")
			action.call())
	p.mouse_entered.connect(func() -> void: Sfx.play("ui_hover"))
	return p


static func item_button(key: String, qty: int, picked: bool, action: Callable) -> Control:
	var d := Items.info(key)
	return icon_button(str(d.get("icon", key)), str(d.get("rarity", "common")), qty, tip(key), picked, action)


static func item_icon(key: String, qty := 1) -> Control:
	var d := Items.info(key)
	return icon_frame(str(d.get("icon", key)), str(d.get("rarity", "common")), qty, tip(key))


static func tip(key: String) -> String:
	return Items.plain(Items.describe(key, ability_name))


static func ability_name(key: String) -> String:
	var a := ability(key)
	return str(a.get("name", key))


## Scheda di un'abilità dal catalogo delle classi.
static var _abilities := {}

static func ability(key: String) -> Dictionary:
	if _abilities.is_empty():
		for c in Net.classes.values():
			for a in c["innate"] + c["learnable"]:
				_abilities[str(a["key"])] = a
	return _abilities.get(key, {})


static func ability_tip(key: String) -> String:
	var a := ability(key)
	if a.is_empty():
		return key
	var cost := "" if int(a["mp_cost"]) == 0 else " · %d MP" % int(a["mp_cost"])
	return "%s%s\n%s\n%s" % [a["name"], cost, folded(str(a["text"])), a["reach"]]


## Testo a capo ogni `width` caratteri: i suggerimenti non lo fanno da soli.
static func folded(text: String, width := 46) -> String:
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


## Griglia di icone che va a capo da sola. `list`: [{key, qty}, ...].
static func item_grid(list: Array, picked: String, on_pick: Callable) -> HFlowContainer:
	var g := HFlowContainer.new()
	g.add_theme_constant_override("h_separation", 3)
	g.add_theme_constant_override("v_separation", 3)
	for it in list:
		var key := str(it["key"])
		g.add_child(item_button(key, int(it.get("qty", 1)), key == picked, func() -> void: on_pick.call(key)))
	return g


## Dal più raro al più comune, poi per nome.
static func by_rarity(a: Dictionary, b: Dictionary) -> bool:
	var ia := Items.info(str(a["key"]))
	var ib := Items.info(str(b["key"]))
	var ra := Items.RARITY_ORDER.find(str(ia.get("rarity", "common")))
	var rb := Items.RARITY_ORDER.find(str(ib.get("rarity", "common")))
	if ra != rb:
		return ra > rb
	return str(ia.get("name", "")) < str(ib.get("name", ""))


## Scheda completa di un oggetto, con le gemme montate.
static func card(key: String, compare := "") -> Control:
	var box := UI.vbox(3)
	var d := Items.info(key)
	var row := UI.hbox(8)
	row.add_child(item_icon(key))
	var head := rich("%s\n[color=#aaa]%s[/color]" % [Items.bb_name(key), cap(str(d.get("rarity_name", ""))) + " · " + str(d.get("slot", ""))])
	row.add_child(head)
	box.add_child(row)
	if d.get("kind") != null:
		box.add_child(note(str(d["kind"])))
	var bonus := Items.bonus_text(d.get("bonus", {}))
	if bonus != "":
		box.add_child(rich(bonus))
	var lines: Array[String] = []
	for e in d.get("effects", []):
		if str(e).begins_with("◇"):
			continue
		lines.append("[color=#9cf]%s[/color]" % e)
	if d.get("teaches") != null:
		lines.append("[color=#fc6]%s[/color]" % UI.hint(ability_tip(str(d["teaches"])), "Insegna: " + ability_name(str(d["teaches"]))))
	if not lines.is_empty():
		box.add_child(rich("\n".join(lines), 0, true))
	var sockets := int(d.get("sockets", 0))
	if sockets > 0:
		var gems := UI.hbox(4)
		gems.add_child(UI.label("Incavi", 11, UI.MUTED))
		var set_gems: Array = d.get("gems", [])
		for i in sockets:
			if i < set_gems.size():
				gems.add_child(icon_frame(str(set_gems[i]), "rare"))
			else:
				gems.add_child(icon_frame("", "common", 1, "Incavo vuoto"))
		box.add_child(gems)
	if d.get("lore") != null:
		box.add_child(note("«%s»" % d["lore"], Color("c8b890")))
	if compare != "" and compare != key:
		var diff := difference(key, compare)
		if diff != "":
			box.add_child(rich("[color=#aaa]Rispetto a %s:[/color] %s" % [Items.name_of(compare), diff], 0, true))
	return box


## Differenze di statistiche fra due oggetti, in verde e in rosso.
static func difference(key: String, other: String) -> String:
	var a: Dictionary = Items.info(key).get("bonus", {})
	var b: Dictionary = Items.info(other).get("bonus", {})
	var parts: Array[String] = []
	for k in Items.STAT_NAMES:
		var n := int(a.get(k, 0)) - int(b.get(k, 0))
		if n != 0:
			parts.append("[color=%s]%s %+d[/color]" % ["#7f7" if n > 0 else "#f88", Items.STAT_NAMES[k], n])
	return " ".join(parts)


## Costo di una lavorazione, con in rosso quel che manca.
static func cost_text(cost: Dictionary, have: Dictionary, coins: int, times := 1) -> String:
	var parts: Array[String] = []
	for m in cost.get("materials", []):
		var need := int(m["qty"]) * times
		if need == 0:
			continue
		var ok := int(have.get(str(m["key"]), 0)) >= need
		parts.append("[color=%s]%d %s[/color]" % ["#cde" if ok else "#f77", need, str(m["name"]).to_lower()])
	var c := int(cost.get("coins", 0)) * times
	if c > 0:
		parts.append("[color=%s]%d monete[/color]" % ["#fd8" if coins >= c else "#f77", c])
	return ", ".join(parts) if not parts.is_empty() else "gratis"


## Maiuscola solo la prima lettera della frase.
static func cap(s: String) -> String:
	return s.left(1).to_upper() + s.substr(1)


static func coins(n: int) -> String:
	var s := str(absi(n))
	var out := ""
	while s.length() > 3:
		out = "." + s.right(3) + out
		s = s.left(s.length() - 3)
	return ("-" if n < 0 else "") + s + out


static func left(seconds: int) -> String:
	if seconds >= 86400:
		return "%d g %d h" % [seconds / 86400, (seconds % 86400) / 3600]
	if seconds >= 3600:
		return "%d h %d min" % [seconds / 3600, (seconds % 3600) / 60]
	return "%d min" % maxi(1, seconds / 60)


## Conferma prima di un'azione che non si annulla.
static func confirm(parent: Control, heading: String, text: String, yes: String, action: Callable) -> void:
	var body := note(text, Color.WHITE)
	body.custom_minimum_size = Vector2(360, 0)
	var box := UI.vbox(8)
	box.add_child(body)
	var m := UI.modal(parent, heading, box, "Annulla")
	var b := UI.button(yes, func() -> void:
		m.queue_free()
		action.call())
	b.theme_type_variation = "MainButton"
	(m.get_meta("row") as Control).add_child(b)


## Barra di avanzamento a pixel.
static func bar(k: float, width: int, color := Color("e0a030")) -> Control:
	var c := Control.new()
	c.custom_minimum_size = Vector2(width, 8)
	c.size_flags_vertical = Control.SIZE_SHRINK_CENTER
	c.draw.connect(func() -> void:
		c.draw_rect(Rect2(0, 0, width, 8), Color("0b0a1a"))
		c.draw_rect(Rect2(1, 1, width - 2, 6), Color("2a2448"))
		var w := roundf((width - 2) * clampf(k, 0.0, 1.0))
		c.draw_rect(Rect2(1, 1, w, 6), color)
		c.draw_rect(Rect2(1, 1, w, 1), color.lightened(0.4)))
	return c


## Unità in piedi, 32x32, dall'atlante degli sprite.
static func sprite(cls: String, people: String, team := 0) -> TextureRect:
	var at := AtlasTexture.new()
	at.atlas = Sprites.atlas()
	at.region = Sprites.region(cls, team, "", "front_idle0", people)
	var t := TextureRect.new()
	t.texture = at
	t.texture_filter = CanvasItem.TEXTURE_FILTER_NEAREST
	t.stretch_mode = TextureRect.STRETCH_KEEP_ASPECT_CENTERED
	t.custom_minimum_size = Vector2(32, 32)
	return t


static func face(cls: String, people: String, team := 0) -> Control:
	var p := PanelContainer.new()
	p.theme_type_variation = "SlotPanel"
	p.size_flags_vertical = Control.SIZE_SHRINK_BEGIN
	p.size_flags_horizontal = Control.SIZE_SHRINK_BEGIN
	var t := Sprites.portrait(cls, team, "", 2, people)
	p.add_child(t)
	return p


## Due colonne: la sinistra di larghezza fissa, tutte e due scorrono da sole.
static func columns(left_box: Control, right_box: Control, left_w: int) -> HBoxContainer:
	var h := UI.hbox(6)
	h.size_flags_vertical = Control.SIZE_EXPAND_FILL
	var a := UI.scroll(left_box)
	a.size_flags_horizontal = Control.SIZE_FILL
	a.custom_minimum_size = Vector2(left_w, 0)
	h.add_child(a)
	h.add_child(VSeparator.new())
	h.add_child(UI.scroll(right_box))
	return h
