extends VBoxContainer
## Scheda «Roster»: le unità a sinistra, a destra scheda, equipaggiamento e
## mestieri (classi, gradi di maestria, talenti, seconda scuola, reazione).

const UI := preload("res://scripts/ui.gd")
const Kit := preload("res://scripts/kit.gd")
const Items := preload("res://scripts/items.gd")
const Glyphs := preload("res://scripts/glyphs.gd")
const PAGES := [["Scheda", "sheet"], ["Equipaggiamento", "gear"], ["Mestieri", "jobs"]]
const STATS := [["max_hp", "HP"], ["max_mp", "MP"], ["atk", "ATK"], ["def", "DEF"], ["mag", "MAG"], ["res", "RES"],
	["spd", "VEL"], ["evade", "SCHIV"], ["mov", "MOV"], ["jump", "SALTO"]]

var menu: Node
var _unit := -1
var _page := "sheet"
## Nella pagina dell'equipaggiamento: slot scelto e oggetto in esame.
var _slot := "weapon"
var _item := ""
var _class := ""


func _ready() -> void:
	size_flags_vertical = Control.SIZE_EXPAND_FILL


func _u() -> Dictionary:
	for u in menu.me["roster"]:
		if int(u["id"]) == _unit:
			return u
	return {}


func refresh() -> void:
	UI.clear(self)
	var roster: Array = menu.me["roster"]
	if (_unit != 0 and _u().is_empty()) or roster.is_empty():
		_unit = int(roster[0]["id"]) if not roster.is_empty() else 0
	var list := UI.vbox(3)
	for u in roster:
		list.add_child(_row(u))
	var add := UI.button("+ Recluta", func() -> void:
		_unit = 0
		refresh())
	add.theme_type_variation = "MainButton"
	list.add_child(add)
	list.add_child(Kit.note("%d unità su %d" % [roster.size(), 12]))
	var body := UI.vbox(6)
	if _unit == 0:
		_recruit(body)
	else:
		_sheet(body, _u())
	add_child(Kit.columns(list, body, 208))


func _row(u: Dictionary) -> Control:
	var id := int(u["id"])
	var b := UI.button("", func() -> void:
		_unit = id
		_item = ""
		_class = ""
		refresh())
	b.toggle_mode = true
	b.set_pressed_no_signal(id == _unit)
	b.custom_minimum_size = Vector2(0, 40)
	var row := UI.hbox(4)
	row.mouse_filter = Control.MOUSE_FILTER_IGNORE
	var s := Kit.sprite(str(u["class"]), str(u["people"]))
	s.mouse_filter = Control.MOUSE_FILTER_IGNORE
	row.add_child(s)
	var t := UI.label("%s\n" % u["name"], 0, UI.ACCENT if id == _unit else Color.WHITE)
	t.text = str(u["name"])
	t.clip_text = true
	var col := UI.vbox(0)
	col.mouse_filter = Control.MOUSE_FILTER_IGNORE
	col.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	col.alignment = BoxContainer.ALIGNMENT_CENTER
	col.add_child(t)
	var sub := UI.label("%s · Lv %d" % [u["class_name"], int(u["level"])], 11, UI.MUTED)
	sub.autowrap_mode = TextServer.AUTOWRAP_OFF
	col.add_child(sub)
	row.add_child(col)
	b.add_child(row)
	UI.full_rect(row)
	row.offset_left = 5
	return b


# ------------------------------------------------------------------ reclute

func _recruit(body: VBoxContainer) -> void:
	body.add_child(Kit.title("Nuova recluta"))
	body.add_child(Kit.note("Ogni recluta arriva con un carattere e una storia. Il carattere decide come combatte quando la guida l'IA e che cosa dice in battaglia. Lascia vuoto il nome per farti sorprendere."))
	var peoples: Array = JSON.parse_string(TacticaEngine.peoples_json())
	var picked := {"class": "vanguard", "people": "human"}
	var name_edit := UI.line_edit("Nome della recluta")
	name_edit.max_length = 16
	name_edit.size_flags_horizontal = Control.SIZE_SHRINK_BEGIN
	body.add_child(name_edit)
	var stage := UI.vbox(6)
	body.add_child(stage)
	var draw := [null]
	draw[0] = func() -> void:
		UI.clear(stage)
		stage.add_child(Kit.seg(peoples.map(func(p: Dictionary) -> Array: return [p["name"], p["key"]]), picked["people"],
			func(k: String) -> void:
				picked["people"] = k
				draw[0].call()))
		for p in peoples:
			if p["key"] == picked["people"]:
				stage.add_child(Kit.note(str(p["traits"])))
		var base := []
		for c in Net.classes.values():
			if bool(c["base"]):
				base.append([c["name"], c["key"]])
		stage.add_child(Kit.seg(base, picked["class"], func(k: String) -> void:
			picked["class"] = k
			draw[0].call()))
		var row := UI.hbox(10)
		row.add_child(Kit.face(picked["class"], picked["people"]))
		var info: Dictionary = Net.classes[picked["class"]]
		var text := UI.vbox(3)
		text.size_flags_horizontal = Control.SIZE_EXPAND_FILL
		text.add_child(Kit.rich(_stats_line(info["stats_lv1"])))
		var names: Array[String] = []
		for a in info["innate"]:
			names.append(UI.hint(Kit.ability_tip(str(a["key"])), str(a["name"])))
		text.add_child(Kit.rich("[color=#aaa]Sa già usare:[/color] " + ", ".join(names)))
		row.add_child(text)
		stage.add_child(row)
	draw[0].call()
	var go := UI.button("Arruola", func() -> void:
		var r := await Net.post_json("/api/roster", {"name": name_edit.text.strip_edges(), "class": picked["class"], "people": picked["people"]})
		if int(r.status) == 200 and r.data is Dictionary and r.data.has("id"):
			_unit = int(r.data["id"])
		await menu._result(r, "Recluta arruolata", "recruit"))
	go.theme_type_variation = "MainButton"
	go.size_flags_horizontal = Control.SIZE_SHRINK_BEGIN
	body.add_child(go)


static func _stats_line(st: Dictionary) -> String:
	var parts: Array[String] = []
	for s in STATS:
		parts.append("[color=#9395a2]%s[/color] %d" % [s[1], int(st[s[0]])])
	return "  ".join(parts)


# ------------------------------------------------------------------ testata

func _sheet(body: VBoxContainer, u: Dictionary) -> void:
	var head := UI.hbox(10)
	head.add_child(Kit.face(str(u["class"]), str(u["people"])))
	var col := UI.vbox(2)
	col.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	var t: Dictionary = u["temper"]
	col.add_child(Kit.rich("[b][color=#f2c75a]%s[/color][/b]   %s · %s · Lv %d   [color=#fa8]%s[/color]" % [
		u["name"], u["people_name"], u["class_name"], int(u["level"]), UI.hint(Kit.folded(Kit.cap(str(t["desc"]))), str(t["name"]))]))
	var xp := UI.hbox(6)
	xp.add_child(UI.label("EXP %d/100" % int(u["xp"]), 11, UI.MUTED))
	xp.add_child(Kit.bar(int(u["xp"]) / 100.0, 160, Color("4aa0e8")))
	col.add_child(xp)
	col.add_child(Kit.note("«%s»" % u["story"], Color("c8b890")))
	head.add_child(col)
	# Cosa porta addosso, sempre in vista.
	var worn := GridContainer.new()
	worn.columns = 4
	worn.add_theme_constant_override("h_separation", 2)
	for k in u["equipment"] + u["bag"]:
		worn.add_child(Kit.item_icon(str(k)))
	head.add_child(worn)
	body.add_child(head)
	body.add_child(Kit.seg(PAGES, _page, func(p: String) -> void:
		_page = p
		refresh()))
	match _page:
		"sheet": _page_sheet(body, u)
		"gear": _page_gear(body, u)
		"jobs": _page_jobs(body, u)


func _page_sheet(body: VBoxContainer, u: Dictionary) -> void:
	body.add_child(Kit.rich(_stats_line(u["stats"])))
	body.add_child(Kit.note("%s Le statistiche contano già equipaggiamento, talenti e lasciti." % u["people_traits"]))
	for s in u["sets"]:
		body.add_child(Kit.rich("[color=#fc6]%s[/color]" % s, 0, true))
	var second: Variant = u["second"]
	var refl: Variant = u["reflex"]
	body.add_child(Kit.rich("[color=#aaa]Seconda scuola:[/color] %s     [color=#aaa]Reazione:[/color] %s" % [
		"nessuna" if second == null else Net.classes[second]["name"],
		"nessuna" if refl == null else UI.hint(Kit.folded(str(refl["desc"])), str(refl["name"]))]))
	body.add_child(HSeparator.new())
	body.add_child(Kit.title("Abilità in battaglia"))
	var grid := GridContainer.new()
	grid.columns = 2
	grid.add_theme_constant_override("h_separation", 12)
	for k in u["usable"]:
		grid.add_child(_ability_line(str(k)))
	body.add_child(grid)
	var learning: Array = (u["abilities"] as Array)
	if not learning.is_empty():
		body.add_child(HSeparator.new())
		body.add_child(Kit.title("Addestramento"))
		body.add_child(Kit.note("Un'abilità insegnata da un oggetto si usa finché lo si indossa. Riempita la barra resta per sempre, e ogni abilità padroneggiata avvicina a nuove classi."))
		for a in learning:
			var row := UI.hbox(8)
			var l := UI.label(str(a["name"]), 0, UI.GOOD if bool(a["mastered"]) else Color.WHITE)
			l.custom_minimum_size = Vector2(190, 0)
			row.add_child(l)
			row.add_child(Kit.bar(float(a["rp"]) / maxf(1.0, float(a["master_rp"])), 150, Color("66c060") if bool(a["mastered"]) else Color("e0a030")))
			row.add_child(UI.label("%d/%d %s" % [int(a["rp"]), int(a["master_rp"]),
				"padroneggiata" if bool(a["mastered"]) else ("in corso" if bool(a["training"]) else "")], 11, UI.MUTED))
			body.add_child(row)
	body.add_child(HSeparator.new())
	var id := int(u["id"])
	var bye := UI.button("Congeda", func() -> void:
		Kit.confirm(menu, "Congedare %s?" % u["name"], "L'unità lascia il roster per sempre, con i suoi gradi e le abilità imparate. L'equipaggiamento torna nell'inventario.",
			"Congeda", func() -> void:
				_unit = -1
				await menu._dismiss(id)))
	bye.size_flags_horizontal = Control.SIZE_SHRINK_BEGIN
	body.add_child(bye)


func _ability_line(key: String) -> Control:
	var a := Kit.ability(key)
	var row := UI.hbox(5)
	row.custom_minimum_size = Vector2(326, 0)
	var ic := TextureRect.new()
	ic.custom_minimum_size = Vector2(9, 9)
	ic.stretch_mode = TextureRect.STRETCH_KEEP_ASPECT_CENTERED
	if a.get("element") != null:
		ic.texture = Glyphs.icon(ELEMENTS.get(str(a["element"]), ""))
	row.add_child(ic)
	var cost := "" if int(a.get("mp_cost", 0)) == 0 else "  [color=#8bf]%d MP[/color]" % int(a["mp_cost"])
	var t := Kit.rich("%s%s\n[color=#9395a2]%s[/color]" % [a.get("name", key), cost, a.get("reach", "")], 0, true)
	t.tooltip_text = Kit.ability_tip(key)
	row.add_child(t)
	return row


const ELEMENTS := {"fuoco": "fire", "ghiaccio": "ice", "fulmine": "thunder", "luce": "holy", "acqua": "water",
	"terra": "earth", "vento": "wind", "ombra": "dark"}


# ------------------------------------------------------------------ equipaggiamento

func _page_gear(body: VBoxContainer, u: Dictionary) -> void:
	var worn := {}
	for k in u["equipment"]:
		worn[str(Items.info(str(k)).get("slot_key", ""))] = str(k)
	var bag: Array = u["bag"]
	var bag_size := 4 if str(u["class"]) == "alchemist" else 2
	var left := UI.vbox(4)
	for s in Kit.SLOTS:
		var slot: String = s[0]
		left.add_child(_slot_row(str(s[1]), slot, str(worn.get(slot, ""))))
	var bag_row := UI.hbox(4)
	for i in bag_size:
		var key := str(bag[i]) if i < bag.size() else ""
		if key == "":
			bag_row.add_child(Kit.icon_button("", "common", 1, "Tasca vuota", _slot == "bag", func() -> void: _pick_slot("bag")))
		else:
			bag_row.add_child(Kit.item_button(key, 1, _slot == "bag", func() -> void: _pick_slot("bag")))
	left.add_child(UI.label("Borsa", 11, UI.MUTED))
	left.add_child(bag_row)
	left.add_child(Kit.note("Oggetti da usare in battaglia: si ricomprano quando si consumano."))

	var right := UI.vbox(5)
	var choices: Array = []
	for it in menu.inventory.get("items", []):
		var d := Items.info(str(it["key"]))
		if str(d.get("slot_key", "")) == _slot and (_slot == "bag" or str(u["class"]) in d["classes"]):
			choices.append(it)
	choices.sort_custom(Kit.by_rarity)
	var current := str(worn.get(_slot, ""))
	right.add_child(UI.label("Nell'inventario, adatti a questa classe" if _slot != "bag" else "Consumabili nell'inventario", 11, UI.MUTED))
	if choices.is_empty():
		right.add_child(Kit.note("Niente di adatto. Guarda all'Emporio, dai mercanti o nelle vendite degli altri giocatori."))
	right.add_child(Kit.item_grid(choices, _item, func(k: String) -> void:
		_item = k
		refresh()))
	var shown := _item if _item != "" else current
	if shown != "":
		var card := UI.vbox(4)
		card.add_child(Kit.card(shown, current if _slot != "bag" else ""))
		var row := UI.hbox(6)
		var id := int(u["id"])
		if _slot == "bag" and _item != "":
			for i in bag_size:
				var pos: int = i
				row.add_child(UI.button("Tasca %d" % (i + 1), func() -> void:
					var next: Array = bag.duplicate()
					if pos < next.size():
						next[pos] = _item
					else:
						next.append(_item)
					await _put_bag(id, next)))
		elif _slot != "bag" and shown != current:
			var wear := UI.button("Indossa", func() -> void:
				var next: Array = []
				for k in u["equipment"]:
					if str(k) != current:
						next.append(str(k))
				next.append(shown)
				_item = ""
				await menu._equip(id, next))
			wear.theme_type_variation = "MainButton"
			row.add_child(wear)
		elif _slot != "bag":
			row.add_child(UI.button("Togli", func() -> void:
				var next: Array = []
				for k in u["equipment"]:
					if str(k) != current:
						next.append(str(k))
				await menu._equip(id, next)))
		if _slot == "bag" and not bag.is_empty():
			row.add_child(UI.button("Svuota la borsa", func() -> void: await _put_bag(id, [])))
		card.add_child(row)
		right.add_child(UI.panel(card, 4))
	elif _slot == "bag" and not bag.is_empty():
		var id := int(u["id"])
		var b := UI.button("Svuota la borsa", func() -> void: await _put_bag(id, []))
		b.size_flags_horizontal = Control.SIZE_SHRINK_BEGIN
		right.add_child(b)
	var h := UI.hbox(8)
	left.custom_minimum_size = Vector2(270, 0)
	right.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	h.add_child(left)
	h.add_child(right)
	body.add_child(h)


func _put_bag(id: int, keys: Array) -> void:
	_item = ""
	await menu._set_bag(id, keys)


func _pick_slot(slot: String) -> void:
	_slot = slot
	_item = ""
	refresh()


func _slot_row(label: String, slot: String, key: String) -> Control:
	var row := UI.hbox(6)
	if key == "":
		row.add_child(Kit.icon_button("", "common", 1, "Vuoto: scegli un oggetto", _slot == slot, func() -> void: _pick_slot(slot)))
	else:
		row.add_child(Kit.item_button(key, 1, _slot == slot, func() -> void: _pick_slot(slot)))
	row.add_child(Kit.rich("[color=#9395a2]%s[/color]\n%s" % [label, "—" if key == "" else Items.bb_name(key)], 0, true))
	return row


# ------------------------------------------------------------------ mestieri

func _page_jobs(body: VBoxContainer, u: Dictionary) -> void:
	var ranks := {}
	for j in u["jobs"]:
		ranks[str(j["class"])] = j
	if _class == "":
		_class = str(u["class"])
	var left := UI.vbox(2)
	left.custom_minimum_size = Vector2(206, 0)
	for c in Net.classes.values():
		var key := str(c["key"])
		var open: bool = key in u["unlocked_classes"]
		var job: Dictionary = ranks.get(key, {})
		var b := UI.button("", func() -> void:
			_class = key
			refresh())
		b.toggle_mode = true
		b.set_pressed_no_signal(key == _class)
		b.custom_minimum_size = Vector2(0, 22)
		var row := UI.hbox(5)
		row.mouse_filter = Control.MOUSE_FILTER_IGNORE
		var mark := TextureRect.new()
		mark.texture = Glyphs.icon("crown" if key == str(u["class"]) else ("star" if open else "lock"))
		mark.stretch_mode = TextureRect.STRETCH_KEEP_ASPECT_CENTERED
		mark.mouse_filter = Control.MOUSE_FILTER_IGNORE
		row.add_child(mark)
		var l := UI.label(str(c["name"]), 0, UI.ACCENT if key == str(u["class"]) else (Color.WHITE if open else Color("7a7c92")))
		l.size_flags_horizontal = Control.SIZE_EXPAND_FILL
		row.add_child(l)
		if not job.is_empty():
			row.add_child(UI.label("grado %d" % int(job["rank"]), 11, UI.MUTED))
		b.add_child(row)
		UI.full_rect(row)
		row.offset_left = 6
		row.offset_right = -6
		left.add_child(b)

	var info: Dictionary = Net.classes[_class]
	var job: Dictionary = ranks.get(_class, {"points": 0, "rank": 1, "next_at": 60, "talents": [0, 0, 0]})
	var open: bool = _class in u["unlocked_classes"]
	var current := _class == str(u["class"])
	var id := int(u["id"])
	var right := UI.vbox(5)
	right.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	var head := UI.hbox(8)
	head.add_child(Kit.sprite(_class, str(u["people"])))
	var col := UI.vbox(2)
	col.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	col.add_child(Kit.title("%s — grado %d di 10" % [info["name"], int(job["rank"])]))
	var pr := UI.hbox(6)
	var next: Variant = job.get("next_at")
	pr.add_child(Kit.bar(1.0 if next == null else float(job["points"]) / float(next), 150))
	pr.add_child(UI.label("%d punti%s" % [int(job["points"]), " · grado massimo" if next == null else " · prossimo a %d" % int(next)], 11, UI.MUTED))
	col.add_child(pr)
	head.add_child(col)
	if current:
		head.add_child(UI.label("Classe attuale", 11, UI.GOOD))
	elif open:
		var go := UI.button("Passa a questa classe", func() -> void: await menu._change_class(id, _class))
		go.theme_type_variation = "MainButton"
		go.size_flags_vertical = Control.SIZE_SHRINK_CENTER
		head.add_child(go)
	right.add_child(head)
	if not open:
		right.add_child(Kit.note("Da sbloccare: %s" % info["requirement"], Color("ffb080")))
	right.add_child(Kit.rich("[color=#aaa]Al livello 1:[/color] " + _stats_line(info["stats_lv1"]), 0, true))

	right.add_child(Kit.title("Talenti"))
	right.add_child(Kit.note("Uno per riga; ai gradi 2, 5 e 8. Si cambiano quando si vuole, fuori dalle partite."))
	var picks: Array = job["talents"]
	for tier in [1, 2, 3]:
		var row := UI.hbox(5)
		var need := 0
		for t in info["talents"]:
			if int(t["tier"]) != tier:
				continue
			need = int(t["rank"])
			var branch := int(t["branch"])
			var on := int(picks[tier - 1]) == branch
			var b := UI.button("", func() -> void:
				var p: Array = picks.map(func(x: Variant) -> int: return int(x))
				p[tier - 1] = 0 if on else branch
				await menu._result(await Net.put_json("/api/roster/%d/job" % id, {"talents": p}), "Talenti aggiornati", "mastery"))
			b.toggle_mode = true
			b.set_pressed_no_signal(on)
			b.disabled = not current or int(job["rank"]) < need
			b.custom_minimum_size = Vector2(0, 50 if str(t["desc"]).length() > 38 else 38)
			b.size_flags_horizontal = Control.SIZE_EXPAND_FILL
			var body2 := Kit.rich("[color=%s]%s[/color]\n[color=#9395a2]%s[/color]" % [
				"#fc6" if on else ("#fff" if not b.disabled else "#888"), t["name"], t["desc"]], 0, true)
			body2.mouse_filter = Control.MOUSE_FILTER_IGNORE
			b.add_child(body2)
			UI.full_rect(body2)
			body2.offset_left = 8
			body2.offset_top = 5
			row.add_child(b)
		var g := UI.label("grado %d" % need, 11, UI.GOOD if int(job["rank"]) >= need else UI.MUTED)
		g.custom_minimum_size = Vector2(48, 0)
		row.add_child(g)
		row.move_child(g, 0)
		right.add_child(row)
	right.add_child(Kit.rich("[color=#aaa]Lascito al grado 10:[/color] %s, per sempre e in ogni classe" % info["legacy"], 0, true))

	right.add_child(HSeparator.new())
	var names: Array[String] = []
	for a in info["innate"]:
		names.append(UI.hint(Kit.ability_tip(str(a["key"])), "[color=#fff]%s[/color]" % a["name"]))
	for a in info["learnable"]:
		names.append(UI.hint(Kit.ability_tip(str(a["key"])), "[color=#8bf]%s[/color]" % a["name"]))
	right.add_child(Kit.rich("[color=#aaa]Abilità[/color] (in azzurro quelle da imparare con gli oggetti): " + ", ".join(names), 0, true))
	right.add_child(Kit.rich("[color=#aaa]Reazione della classe:[/color] %s — %s" % [info["reflex"]["name"], info["reflex"]["desc"]], 0, true))

	right.add_child(HSeparator.new())
	right.add_child(Kit.title("Seconda scuola e reazione"))
	right.add_child(Kit.note("Al grado 3 in una classe puoi usarne le abilità innate e padroneggiate come seconda scuola; al grado 4 ne impari la reazione."))
	var seconds := [["Nessuna", ""]]
	for k in u["seconds"]:
		seconds.append([Net.classes[k]["name"], k])
	right.add_child(Kit.seg(seconds, "" if u["second"] == null else str(u["second"]), func(k: String) -> void:
		await menu._result(await Net.put_json("/api/roster/%d/job" % id, {"second": k}), "Seconda scuola aggiornata"), true))
	var reflexes := [["Nessuna", ""]]
	for r in u["reflexes"]:
		reflexes.append([r["name"], r["key"]])
	var rs := Kit.seg(reflexes, "" if u["reflex"] == null else str(u["reflex"]["key"]), func(k: String) -> void:
		await menu._result(await Net.put_json("/api/roster/%d/job" % id, {"reflex": k}), "Reazione aggiornata"), true)
	for i in (u["reflexes"] as Array).size():
		rs.get_child(i + 1).tooltip_text = Kit.folded(str(u["reflexes"][i]["desc"]))
	right.add_child(rs)
	var h := UI.hbox(8)
	h.add_child(left)
	h.add_child(right)
	body.add_child(h)
