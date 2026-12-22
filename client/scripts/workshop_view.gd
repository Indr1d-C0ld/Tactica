extends VBoxContainer
## Scheda «Bottega»: quattro mestieri con il loro livello. Al banco si lavora un
## oggetto alla volta (tempra, raffina, incanta, riforgia, corrompi...); poi
## gemme, trasmutazione, progetti della forgia e alchimia.

const UI := preload("res://scripts/ui.gd")
const Kit := preload("res://scripts/kit.gd")
const Items := preload("res://scripts/items.gd")
const PAGES := [["Banco", "bench"], ["Gemme", "gems"], ["Trasmuta", "transmute"], ["Forgia", "forge"], ["Alchimia", "brew"], ["Materiali", "stock"]]
const OP_SOUND := {"temper": "forge", "refine": "forge", "polish": "forge", "enchant": "enchant", "hone": "enchant",
	"reforge": "enchant", "drill": "gem", "socket": "gem", "unsocket": "gem", "corrupt": "dark", "cleanse": "cleanse", "crest": "mastery"}

var menu: Node
var _data: Dictionary = {}
var _page := "bench"
var _item := ""
var _bench: Dictionary = {}
var _mix: Array = []
var _plan := {"base": "", "tier": 0, "rarity": "common", "essence": ""}
var _quote: Dictionary = {}
var _dose := {}
## Esito dell'ultima lavorazione, mostrato in cima: [testo, colore, chiave].
var _last: Array = []


func _ready() -> void:
	size_flags_vertical = Control.SIZE_EXPAND_FILL


func refresh() -> void:
	var r := await Net.get_json("/api/craft")
	if int(r.status) != 200:
		UI.clear(self)
		add_child(UI.label(Net.error_text(r), 0, UI.BAD))
		return
	_data = r.data
	if _item != "" and _qty(_item) == 0:
		_item = ""
		_bench = {}
	_draw_page()


func _qty(key: String) -> int:
	for it in menu.inventory.get("items", []):
		if str(it["key"]) == key:
			return int(it["qty"])
	return 0


func _have() -> Dictionary:
	var h := {}
	for m in _data["materials"]:
		h[str(m["key"])] = int(m["qty"])
	return h


func _coins() -> int:
	return int(_data["coins"])


func _level(craft: String) -> int:
	for c in _data["crafts"]:
		if str(c["key"]) == craft:
			return int(c["level"])
	return 1


func _items(slots: Array) -> Array:
	var out: Array = []
	for it in menu.inventory.get("items", []):
		if str(Items.info(str(it["key"])).get("slot_key", "")) in slots:
			out.append(it)
	out.sort_custom(Kit.by_rarity)
	return out


func _draw_page() -> void:
	if _data.is_empty():
		return
	UI.clear(self)
	var top := UI.hbox(14)
	for c in _data["crafts"]:
		var col := UI.vbox(1)
		var next: Variant = c["next"]
		col.add_child(UI.label("%s %d" % [c["name"], int(c["level"])], 0, UI.ACCENT))
		var k := 1.0 if next == null else (float(c["xp"]) - float(c["from"])) / maxf(1.0, float(next) - float(c["from"]))
		var b := Kit.bar(k, 120)
		col.add_child(b)
		col.tooltip_text = "Salendo di livello: %s\nEsperienza %d%s" % [Kit.folded(str(c["perk"])), int(c["xp"]), "" if next == null else " su %d" % int(next)]
		top.add_child(col)
	add_child(top)
	var bar := UI.hbox(8)
	bar.add_child(Kit.seg(PAGES, _page, func(p: String) -> void:
		_page = p
		_last = []
		_draw_page()))
	bar.get_child(0).size_flags_horizontal = Control.SIZE_EXPAND_FILL
	bar.add_child(UI.label("%s monete" % Kit.coins(_coins()), 0, UI.ACCENT))
	add_child(bar)
	if not _last.is_empty():
		var row := UI.hbox(8)
		if str(_last[2]) != "":
			row.add_child(Kit.item_icon(str(_last[2])))
		var l := UI.label(str(_last[0]), 0, _last[1])
		l.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
		l.size_flags_horizontal = Control.SIZE_EXPAND_FILL
		row.add_child(l)
		add_child(UI.panel(row, 0))
	match _page:
		"bench": _page_bench()
		"gems": _page_gems()
		"transmute": _page_transmute()
		"forge": _page_forge()
		"brew": _page_brew()
		"stock": _page_stock()


## Risposta di una lavorazione: suono secondo l'esito, nuovo oggetto in vista.
func _done(r: Dictionary, sound: String, follow := false) -> void:
	if int(r.status) != 200:
		menu._say(Net.error_text(r), true)
		return
	var d: Dictionary = r.data
	if d.has("crafted"):
		d = d["crafted"]
	var made: Variant = d.get("item")
	var key := ""
	if made is Dictionary:
		key = str(made["key"])
		Net.items[key] = made
	if d.get("gem") is Dictionary:
		Net.items[str(d["gem"]["key"])] = d["gem"]
	var good := str(d["verdict"]) == "done"
	var text := str(d["message"])
	var gained: Array[String] = []
	for m in d.get("gained", []):
		gained.append("%d %s" % [int(m["qty"]), str(m["name"]).to_lower()])
	if not gained.is_empty():
		text += " Ricavi: " + ", ".join(gained) + "."
	var up: Variant = d.get("level_up")
	if up is Dictionary:
		for c in d["workshop"]["crafts"]:
			if str(c["key"]) == str(up["craft"]):
				text += " %s di livello %d!" % [c["name"], int(up["level"])]
	Sfx.play("mastery" if up is Dictionary else (sound if good else "flop"))
	_last = [text, UI.GOOD if good else UI.BAD, key]
	if follow:
		_item = key
		_bench = {}
	await menu.reload_goods()
	if follow and key != "":
		await _load_bench()
	await refresh()


# ------------------------------------------------------------------ banco

func _load_bench() -> void:
	var r := await Net.get_json("/api/craft/bench?item=" + _item.uri_encode())
	_bench = r.data if int(r.status) == 200 else {}


func _page_bench() -> void:
	var left := UI.vbox(4)
	var gear := _items(["weapon", "armor", "head", "accessory"])
	if gear.is_empty():
		left.add_child(Kit.note("Nessun oggetto libero nell'inventario. Quel che è indossato va prima tolto."))
	left.add_child(Kit.item_grid(gear, _item, func(k: String) -> void:
		_item = k
		await _load_bench()
		_draw_page()))
	left.add_child(HSeparator.new())
	left.add_child(Kit.note("Smantellare rende materiali secondo tipo, rarità e materiale dell'oggetto."))
	for rar in ["common", "uncommon", "rare"]:
		var keys: Array = []
		for it in gear:
			if str(Items.info(str(it["key"])).get("rarity", "")) == rar:
				for i in int(it["qty"]):
					keys.append(str(it["key"]))
		if keys.is_empty():
			continue
		var one := keys.size() == 1
		var label: String = {"common": "comune" if one else "comuni", "uncommon": "non comune" if one else "non comuni", "rare": "raro" if one else "rari"}[rar]
		left.add_child(UI.button("Smantella %d %s" % [keys.size(), label], func() -> void:
			Kit.confirm(menu, "Smantellare %d %s?" % [keys.size(), "oggetto " + label if one else "oggetti " + label], "Diventano materiali. Non si torna indietro.", "Smantella",
				func() -> void: _done(await Net.post_json("/api/craft/salvage", {"items": keys.slice(0, 200)}), "salvage"))))
	var right := UI.vbox(5)
	if _item == "":
		right.add_child(Kit.note("Scegli un oggetto da lavorare. Ogni lavorazione dà esperienza al suo mestiere; più il mestiere cresce, più i risultati sono buoni."))
	else:
		_draw_bench(right)
	add_child(Kit.columns(left, right, 292))


func _draw_bench(right: VBoxContainer) -> void:
	right.add_child(Kit.card(_item))
	var key := _item
	var sal := UI.button("Smantella", func() -> void:
		var go := func() -> void: _done(await Net.post_json("/api/craft/salvage", {"item": key}), "salvage", true)
		if Items.RARITY_ORDER.find(str(Items.info(key).get("rarity", "common"))) >= 2:
			Kit.confirm(menu, "Smantellare %s?" % Items.name_of(key), "L'oggetto diventa materiali. Non si torna indietro.", "Smantella", go)
		else:
			go.call())
	sal.size_flags_horizontal = Control.SIZE_SHRINK_BEGIN
	right.add_child(sal)
	right.add_child(HSeparator.new())
	if _bench.is_empty():
		right.add_child(Kit.note("Merce dell'Emporio, fatta in serie: si può solo smantellare. Si lavorano gli oggetti trovati, forgiati o comprati da mercanti e giocatori."))
		return
	var have := _have()
	for o in _bench["ops"]:
		var row := UI.hbox(8)
		var op := str(o["op"])
		var arg := str(o["arg"])
		var blocked: bool = o.get("blocked") != null
		var b := UI.button(str(o["name"]).get_slice(":", 0), func() -> void:
			var go := func() -> void:
				_done(await Net.post_json("/api/craft/work", {"item": key, "op": op, "arg": arg}), OP_SOUND.get(op, "forge"), true)
			if op == "corrupt":
				Kit.confirm(menu, "Corrompere %s?" % Items.name_of(key),
					"Riesce %d volte su 100: affissi più forti e una maledizione. Se fallisce l'oggetto peggiora." % int(o["chance"] if o["chance"] != null else 0), "Corrompi", go)
			else:
				go.call())
		b.custom_minimum_size = Vector2(98, 0)
		b.size_flags_vertical = Control.SIZE_SHRINK_CENTER
		b.disabled = blocked or not bool(o["affordable"])
		row.add_child(b)
		var detail := str(o["name"]).get_slice(":", 1).strip_edges() if ":" in str(o["name"]) else ""
		var text := ("[color=#fff]%s[/color] — " % detail if detail != "" else "") + str(o["desc"])
		if blocked:
			text = "[color=#777]%s[/color]" % o["blocked"]
		else:
			text += "\n" + Kit.cost_text(o["cost"], have, _coins())
			if o.get("chance") != null:
				text += " · [color=#fc6]riesce al %d%%[/color]" % int(o["chance"])
		var t := Kit.rich(text, 0, true)
		if o.get("preview") is Dictionary:
			var after: Dictionary = o["preview"]
			Net.items[str(after["key"])] = after
			var diff := Kit.difference(str(after["key"]), key)
			if diff != "":
				t.text += "  " + diff
			t.tooltip_text = "Diventa:\n" + Kit.tip(str(after["key"]))
		row.add_child(t)
		right.add_child(row)


# ------------------------------------------------------------------ gemme

func _page_gems() -> void:
	var box := UI.vbox(5)
	box.add_child(Kit.note("Tre gemme uguali si fondono in una più pura; un gioielliere esperto a volte ne salta un grado. Le gemme si montano al banco, negli incavi degli oggetti."))
	var gems := _items(["gem"])
	if gems.is_empty():
		box.add_child(Kit.note("Nessuna gemma. Si trovano nel bottino, dai mercanti e fra le vendite dei giocatori."))
	var grid := GridContainer.new()
	grid.columns = 2
	grid.add_theme_constant_override("h_separation", 16)
	for it in gems:
		var key := str(it["key"])
		var row := UI.hbox(6)
		row.custom_minimum_size = Vector2(440, 0)
		row.add_child(Kit.item_icon(key, int(it["qty"])))
		var d := Items.info(key)
		row.add_child(Kit.rich("%s\n[color=#9cf]%s[/color]" % [Items.bb_name(key), ", ".join(PackedStringArray(d.get("effects", [])))], 0, true))
		var b := UI.low(UI.button("Fondi 3", func() -> void:
			_done(await Net.post_json("/api/craft/fuse", {"gem": key}), "gem")))
		b.disabled = int(it["qty"]) < 3
		row.add_child(b)
		grid.add_child(row)
	box.add_child(grid)
	add_child(UI.scroll(box))


# ------------------------------------------------------------------ trasmutazione

func _page_transmute() -> void:
	var box := UI.vbox(5)
	box.add_child(Kit.note("Tre oggetti della stessa rarità ne diventano uno della rarità superiore, del materiale migliore fra i tre. Tre epici danno un leggendario."))
	var tray := UI.hbox(6)
	for i in 3:
		var pos: int = i
		if i < _mix.size():
			tray.add_child(Kit.item_button(str(_mix[i]), 1, false, func() -> void:
				_mix.remove_at(pos)
				_draw_page()))
		else:
			tray.add_child(Kit.icon_frame("", "common", 1, "Scegli un oggetto qui sotto"))
	var go := UI.low(UI.button("Trasmuta", func() -> void:
		var items := _mix.duplicate()
		_mix.clear()
		_done(await Net.post_json("/api/craft/transmute", {"items": items}), "rare")))
	go.theme_type_variation = "MainButton"
	go.disabled = _mix.size() < 3
	tray.add_child(go)
	var rar := str(Items.info(str(_mix[0])).get("rarity", "")) if not _mix.is_empty() else ""
	if rar != "":
		var k := Items.RARITY_ORDER.find(rar) + 1
		var cost := {"coins": 100 * k * k, "materials": [{"key": "arcane_dust", "name": "polvere arcana", "qty": 2 * k}]}
		if rar == "epic":
			cost["materials"].append({"key": "star_dust", "name": "polvere di stella", "qty": 1})
			cost["materials"].append({"key": "legend_shard", "name": "frammento leggendario", "qty": 1})
		tray.add_child(Kit.rich("Verrà un oggetto [color=#%s]%s[/color]\n%s" % [Items.color(Items.RARITY_ORDER[k]).to_html(false),
			Items.RARITY_NAMES[Items.RARITY_ORDER[k]], Kit.cost_text(cost, _have(), _coins())], 0, true))
	box.add_child(tray)
	box.add_child(HSeparator.new())
	var pool: Array = []
	for it in _items(["weapon", "armor", "head", "accessory"]):
		var key := str(it["key"])
		var r := str(Items.info(key).get("rarity", ""))
		var free := int(it["qty"]) - _mix.count(key)
		if free > 0 and Items.info(key).get("kind") != null and r not in ["legendary", "mythic"] and (rar == "" or r == rar):
			pool.append({"key": key, "qty": free})
	box.add_child(Kit.item_grid(pool, "", func(k: String) -> void:
		if _mix.size() < 3:
			_mix.append(k)
			_draw_page()))
	add_child(UI.scroll(box))


# ------------------------------------------------------------------ forgia

func _page_forge() -> void:
	var left := UI.vbox(2)
	var plans: Array = _data["blueprints"]
	if str(_plan["base"]) == "":
		_plan["base"] = str(plans[0]["code"])
	var plan: Dictionary = {}
	var by_slot := {}
	for p in plans:
		if str(p["code"]) == str(_plan["base"]):
			plan = p
		by_slot.get_or_add(str(p["slot"]), []).append(p)
	for s in Kit.SLOTS:
		left.add_child(UI.label(str(s[1]), 11, UI.MUTED))
		var g := HFlowContainer.new()
		g.add_theme_constant_override("h_separation", 3)
		g.add_theme_constant_override("v_separation", 3)
		for p in by_slot.get(s[0], []):
			var code := str(p["code"])
			g.add_child(Kit.icon_button(code, "common", 1, str(p["name"]), code == str(_plan["base"]), func() -> void:
				_plan["base"] = code
				await _ask_quote()))
		left.add_child(g)
	var right := UI.vbox(6)
	var head := UI.hbox(8)
	head.add_child(Kit.icon_frame(str(plan["code"]), str(_plan["rarity"])))
	var who: Array[String] = []
	for c in plan["classes"]:
		who.append(str(Net.classes.get(c, {}).get("name", c)))
	head.add_child(Kit.rich("[color=#f2c75a]%s[/color]\n[color=#9395a2]%s[/color]" % [plan["name"], ", ".join(who)], 0, true))
	right.add_child(head)
	_plan["tier"] = clampi(int(_plan["tier"]), 0, (plan["tiers"] as Array).size() - 1)
	var tiers := []
	for i in (plan["tiers"] as Array).size():
		tiers.append([Kit.cap(str(plan["tiers"][i])), i])
	right.add_child(UI.label("Materiale", 11, UI.MUTED))
	right.add_child(Kit.seg(tiers, int(_plan["tier"]), func(v: int) -> void:
		_plan["tier"] = v
		await _ask_quote()))
	right.add_child(UI.label("Rarità", 11, UI.MUTED))
	right.add_child(Kit.seg((_data["blueprint_rarities"] as Array).map(func(r: Array) -> Array: return [Kit.cap(str(r[1])), r[0]]), _plan["rarity"], func(v: String) -> void:
		_plan["rarity"] = v
		await _ask_quote()))
	right.add_child(UI.label("Essenza: lega gli affissi a un elemento", 11, UI.MUTED))
	var ess := [["Nessuna", ""]]
	for e in _data["essences"]:
		ess.append([Kit.cap(str(e[1])), e[0]])
	right.add_child(Kit.seg(ess, _plan["essence"], func(v: String) -> void:
		_plan["essence"] = v
		await _ask_quote(), true))
	var row := UI.hbox(8)
	var go := UI.low(UI.button("Forgia", func() -> void:
		var body := _plan.duplicate()
		_done(await Net.post_json("/api/craft/forge", body), "forge")))
	go.theme_type_variation = "MainButton"
	row.add_child(go)
	if _quote.is_empty():
		_ask_quote.call_deferred()
	elif _quote.has("error"):
		go.disabled = true
		row.add_child(Kit.note(str(_quote["error"]), UI.BAD))
	else:
		row.add_child(Kit.rich("Costo: " + Kit.cost_text(_quote, _have(), _coins()), 0, true))
	right.add_child(row)
	right.add_child(Kit.note("Progetti più rari e materiali migliori si aprono salendo di livello come fabbro (ora %d)." % _level("smith")))
	add_child(Kit.columns(left, right, 380))


func _ask_quote() -> void:
	var body := _plan.duplicate()
	body["quote"] = true
	var r := await Net.post_json("/api/craft/forge", body)
	_quote = r.data["cost"] if int(r.status) == 200 else {"error": Net.error_text(r)}
	if _page == "forge":
		_draw_page()


# ------------------------------------------------------------------ alchimia

func _page_brew() -> void:
	var box := UI.vbox(4)
	box.add_child(Kit.note("Le qualità più alte si aprono salendo di livello come alchimista (ora %d)." % _level("alchemist")))
	var grid := GridContainer.new()
	grid.columns = 2
	grid.add_theme_constant_override("h_separation", 14)
	grid.add_theme_constant_override("v_separation", 6)
	var have := _have()
	for rec in _data["recipes"]:
		var code := str(rec["code"])
		var tiers: Array = rec["tiers"]
		var t := clampi(int(_dose.get(code, 0)), 0, tiers.size() - 1)
		var made: Dictionary = tiers[t][0]
		Net.items[str(made["key"])] = made
		var row := UI.hbox(6)
		row.custom_minimum_size = Vector2(450, 0)
		row.add_child(Kit.item_icon(str(made["key"]), _qty(str(made["key"]))))
		row.add_child(Kit.rich("%s\n[color=#9395a2]%s[/color]\n%s" % [Items.bb_name(str(made["key"])),
			", ".join(PackedStringArray(made["effects"])), Kit.cost_text(tiers[t][1], have, _coins())], 0, true))
		var pick := UI.vbox(2)
		pick.size_flags_vertical = Control.SIZE_SHRINK_CENTER
		var qs := UI.option(range(tiers.size()).map(func(i: int) -> Array: return [["I", "II", "III", "IV", "V", "VI"][i], i]), t)
		qs.item_selected.connect(func(i: int) -> void:
			_dose[code] = i
			_draw_page())
		pick.add_child(qs)
		var b := UI.hbox(2)
		for n in [1, 5]:
			b.add_child(UI.button("×%d" % n, func() -> void:
				_done(await Net.post_json("/api/craft/brew", {"recipe": code, "tier": t, "qty": n}), "brew")))
		pick.add_child(b)
		row.add_child(pick)
		grid.add_child(row)
	box.add_child(grid)
	add_child(UI.scroll(box))


# ------------------------------------------------------------------ materiali

func _page_stock() -> void:
	var box := UI.vbox(5)
	box.add_child(Kit.note("Erbe e materiali comuni arrivano a ogni partita; gli altri smantellando oggetti, dai nemici d'élite, dai mercanti e dal mercato."))
	var grid := GridContainer.new()
	grid.columns = 3
	grid.add_theme_constant_override("h_separation", 14)
	for m in _data["materials"]:
		var row := UI.hbox(6)
		row.custom_minimum_size = Vector2(296, 0)
		row.add_child(Kit.icon_frame("mat_" + str(m["key"]), "common" if int(m["price"]) < 50 else ("rare" if int(m["price"]) < 400 else "legendary")))
		row.add_child(Kit.rich("%s\n[color=%s]%d[/color] [color=#9395a2]· valore %d[/color]" % [m["name"], "#fff" if int(m["qty"]) > 0 else "#777", int(m["qty"]), int(m["price"])], 0, true))
		grid.add_child(row)
	box.add_child(grid)
	add_child(UI.scroll(box))
