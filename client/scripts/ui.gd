extends RefCounted
## Piccole funzioni per costruire l'interfaccia da codice.

const TEAM_COLORS := [Color(0.25, 0.47, 0.9), Color(0.85, 0.3, 0.25)]
const ACCENT := Color(0.95, 0.78, 0.35)
const MUTED := Color(0.65, 0.68, 0.75)
const BAD := Color(0.95, 0.4, 0.35)
const GOOD := Color(0.45, 0.85, 0.5)
## Caratteri bitmap a 960x540: 15 pixel per il testo, il doppio per i titoli,
## 11 (altro disegno, `small_font`) per le didascalie.
const FONT_M := 15
const FONT_L := 30
const FONT_S := 11


static var _fonts := {}


## Font bitmap del gioco, ingrandibile solo per numeri interi.
static func font(name: String) -> FontFile:
	if not _fonts.has(name):
		var f: FontFile = load("res://assets/fonts/%s.fnt" % name)
		f.fixed_size_scale_mode = TextServer.FIXED_SIZE_SCALE_INTEGER_ONLY
		f.antialiasing = TextServer.FONT_ANTIALIASING_NONE
		_fonts[name] = f
	return _fonts[name]


static func small_font() -> FontFile:
	return font("tactica")


## Testi fitti (diario, statistiche) nel carattere piccolo.
static func make_small(c: Control) -> void:
	if c is RichTextLabel:
		for k in ["normal", "bold", "italics", "bold_italics", "mono"]:
			c.add_theme_font_override(k + "_font", small_font())
			c.add_theme_font_size_override(k + "_font_size", FONT_S)
	else:
		c.add_theme_font_override("font", small_font())
		c.add_theme_font_size_override("font_size", FONT_S)


static func label(text: String, size := 0, color := Color(0, 0, 0, 0)) -> Label:
	var l := Label.new()
	l.text = text
	if size > 0:
		# Le dimensioni richieste vengono ricondotte a multipli interi del font.
		l.add_theme_font_size_override("font_size", FONT_L if size >= 24 else FONT_M)
	if size > 0 and size < 14:
		make_small(l)
	if color.a > 0:
		l.add_theme_color_override("font_color", color)
	if text.length() > 60:
		# I testi lunghi vanno a capo invece di uscire dallo schermo.
		l.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
		l.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	return l


static func button(text: String, action: Callable) -> Button:
	var b := Button.new()
	b.text = text
	# Prima il suono: l'azione può togliere il pulsante dallo schermo.
	b.pressed.connect(func() -> void:
		var sfx := b.get_node_or_null("/root/Sfx")
		if sfx != null:
			sfx.play("ui_click"))
	b.pressed.connect(action)
	b.mouse_entered.connect(func() -> void:
		var sfx := b.get_node_or_null("/root/Sfx")
		if sfx != null and not b.disabled:
			sfx.play("ui_hover"))
	return b


## Pulsante accanto a un'icona: resta della sua altezza invece di allungarsi.
static func low(b: Button) -> Button:
	b.size_flags_vertical = Control.SIZE_SHRINK_CENTER
	return b


static func hbox(sep := 6) -> HBoxContainer:
	var h := HBoxContainer.new()
	h.add_theme_constant_override("separation", sep)
	return h


static func vbox(sep := 4) -> VBoxContainer:
	var v := VBoxContainer.new()
	v.add_theme_constant_override("separation", sep)
	return v


static func panel(child: Control, pad := 4) -> PanelContainer:
	var p := PanelContainer.new()
	var m := MarginContainer.new()
	for side in ["left", "right", "top", "bottom"]:
		m.add_theme_constant_override("margin_" + side, pad)
	m.add_child(child)
	p.add_child(m)
	return p


static func scroll(child: Control) -> ScrollContainer:
	var s := ScrollContainer.new()
	s.horizontal_scroll_mode = ScrollContainer.SCROLL_MODE_DISABLED
	s.size_flags_vertical = Control.SIZE_EXPAND_FILL
	s.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	child.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	s.add_child(child)
	return s


static func line_edit(placeholder: String, text := "", secret := false) -> LineEdit:
	var e := LineEdit.new()
	e.placeholder_text = placeholder
	e.text = text
	e.secret = secret
	e.custom_minimum_size = Vector2(200, 0)
	return e


static func option(items: Array, selected := 0) -> OptionButton:
	## `items`: lista di [testo, valore].
	var o := OptionButton.new()
	for i in items.size():
		o.add_item(str(items[i][0]), i)
		o.set_item_metadata(i, items[i][1])
	if items.size() > 0:
		o.select(clampi(selected, 0, items.size() - 1))
	return o


## Finestra al centro, sopra un velo: `content` dentro, `title` in testa.
## Restituisce il nodo da liberare per chiuderla; Esc e «Chiudi» lo fanno da soli.
static func modal(parent: Control, title: String, content: Control, closing := "Chiudi") -> Control:
	var veil := ColorRect.new()
	veil.color = Color(0.04, 0.04, 0.1, 0.6)
	parent.add_child(veil)
	full_rect(veil)
	veil.z_index = 50
	var center := CenterContainer.new()
	veil.add_child(center)
	full_rect(center)
	var box := vbox(6)
	box.add_child(label(title, 0, ACCENT))
	box.add_child(HSeparator.new())
	box.add_child(content)
	var row := hbox()
	row.alignment = BoxContainer.ALIGNMENT_END
	var b := button(closing, func() -> void: veil.queue_free())
	var esc := Shortcut.new()
	var key := InputEventKey.new()
	key.keycode = KEY_ESCAPE
	esc.events = [key]
	b.shortcut = esc
	b.shortcut_in_tooltip = false
	row.add_child(b)
	box.add_child(row)
	center.add_child(panel(box))
	veil.set_meta("row", row)
	return veil


static func clear(node: Node) -> void:
	for c in node.get_children():
		node.remove_child(c)
		c.queue_free()


static func full_rect(c: Control) -> void:
	c.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)


## Testo con un suggerimento al passaggio, in BBCode. Apostrofi, virgolette e
## parentesi quadre nel suggerimento romperebbero il marcatore: si sostituiscono.
static func hint(tip: String, text: String) -> String:
	var t := tip.replace("'", "’").replace("\"", "”").replace("[", "(").replace("]", ")")
	return "[hint=%s]%s[/hint]" % [t, text]
