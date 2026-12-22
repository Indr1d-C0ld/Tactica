extends VBoxContainer
## Scheda «Mercato», in quattro banchi: le vendite fra giocatori (annunci,
## aste, richieste d'acquisto), i mercanti con cui trattare, l'emporio a prezzo
## fisso e la posta dove arrivano consegne e ricavi.

const UI := preload("res://scripts/ui.gd")
const Kit := preload("res://scripts/kit.gd")
const Items := preload("res://scripts/items.gd")
const PEOPLE_PAGES := [["Annunci", "board"], ["Metti in vendita", "sell"], ["Richieste", "orders"], ["I miei affari", "mine"]]
const SLOT_FILTER := [["Ogni tipo", ""], ["Armi", "weapon"], ["Armature", "armor"], ["Copricapi", "head"], ["Accessori", "accessory"],
	["Consumabili", "bag"], ["Gemme", "gem"], ["Materiali", "material"]]
const SORTS := [["Più recenti", ""], ["Prezzo crescente", "price"], ["Prezzo decrescente", "price_desc"], ["In scadenza", "ending"]]
const HAGGLE_SOUND := {"deal": "coins", "counter": "haggle", "insult": "ui_error", "fed_up": "flop"}

var menu: Node
var _hall := "people"
var _page := "board"
var _query := {"q": "", "slot": "", "rarity": "", "class": "", "sort": "", "page": 0}
var _good := ""
var _price: Dictionary = {}
var _merchant := ""
var _counter: Dictionary = {}
var _deal: Array = []  # ["buy", indice] oppure ["sell", chiave]
var _shop_key := ""
var _mail_n := 0


func _ready() -> void:
	size_flags_vertical = Control.SIZE_EXPAND_FILL


func refresh() -> void:
	_mail_n = int(menu.me.get("mail", 0))
	await _draw_page()


func open(hall: String, page := "board") -> void:
	_hall = hall
	_page = page
	await _draw_page()


func _draw_page() -> void:
	UI.clear(self)
	var bar := UI.hbox(8)
	var halls := Kit.seg([["Tra giocatori", "people"], ["Mercanti", "merchants"], ["Emporio", "shop"],
		["Posta" + (" (%d)" % _mail_n if _mail_n > 0 else ""), "mail"]], _hall, func(h: String) -> void:
			_hall = h
			_draw_page())
	halls.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	bar.add_child(halls)
	bar.add_child(UI.label("%s monete" % Kit.coins(int(menu.inventory.get("coins", 0))), 0, UI.ACCENT))
	add_child(bar)
	var box := UI.vbox(5)
	box.size_flags_vertical = Control.SIZE_EXPAND_FILL
	add_child(box)
	match _hall:
		"people": await _people(box)
		"merchants": await _merchants(box)
		"shop": _shop(box)
		"mail": await _mail(box)


## Mentre si aspettava il server la pagina è stata ridisegnata?
static func _stale(box: Variant) -> bool:
	return not is_instance_valid(box) or not (box as Node).is_inside_tree()


## Risposta di una compravendita: messaggio, suono, inventario aggiornato.
func _done(r: Dictionary, sound := "coins") -> bool:
	if int(r.status) != 200:
		menu._say(Net.error_text(r), true)
		return false
	Sfx.play(sound)
	if r.data is Dictionary and r.data.has("message"):
		menu._say(str(r.data["message"]))
	await menu.reload_goods()
	_mail_n = int(menu.me.get("mail", 0))
	await _draw_page()
	return true


static func _good_tip(g: Dictionary) -> String:
	if g.get("item") is Dictionary:
		Net.items[str(g["key"])] = g["item"]
		return Kit.tip(str(g["key"]))
	return "%s\nvalore %d" % [g["name"], int(g["price"])]


static func _good_icon(g: Dictionary, qty := 1) -> Control:
	return Kit.icon_frame(str(g["icon"]), str(g["rarity"]), qty, _good_tip(g))


static func _good_name(g: Dictionary) -> String:
	return "[color=#%s]%s[/color]" % [Items.color(str(g["rarity"])).to_html(false), g["name"]]


static func _good_line(g: Dictionary) -> String:
	if not (g.get("item") is Dictionary):
		return "materiale"
	var d: Dictionary = g["item"]
	var b := Items.bonus_text(d.get("bonus", {}))
	var fx := ", ".join(PackedStringArray(d.get("effects", [])))
	return b + (" · " if b != "" and fx != "" else "") + fx


# ------------------------------------------------------------------ tra giocatori

func _people(box: VBoxContainer) -> void:
	box.add_child(Kit.seg(PEOPLE_PAGES, _page, func(p: String) -> void:
		_page = p
		_draw_page(), true))
	match _page:
		"board": await _board(box)
		"sell": await _sell(box)
		"orders": await _orders(box)
		"mine": await _mine(box)


func _board(box: VBoxContainer) -> void:
	var row := UI.hbox(4)
	var q := UI.line_edit("Cerca", str(_query["q"]))
	q.custom_minimum_size = Vector2(130, 0)
	q.text_submitted.connect(func(t: String) -> void: _search("q", t))
	row.add_child(q)
	var rar := [["Ogni rarità", ""]]
	for k in Items.RARITY_ORDER:
		rar.append([Kit.cap(str(Items.RARITY_NAMES[k])), k])
	var cls := [["Ogni classe", ""]]
	for c in Net.classes.values():
		cls.append([c["name"], c["key"]])
	for f in [["slot", SLOT_FILTER], ["rarity", rar], ["class", cls], ["sort", SORTS]]:
		var field: String = f[0]
		var list: Array = f[1]
		var at := 0
		for i in list.size():
			if str(list[i][1]) == str(_query[field]):
				at = i
		var o := UI.option(list, at)
		o.item_selected.connect(func(i: int) -> void: _search(field, o.get_item_metadata(i)))
		o.clip_text = true
		o.custom_minimum_size = Vector2(132, 0)
		row.add_child(o)
	row.add_child(UI.button("Cerca", func() -> void: _search("q", q.text)))
	box.add_child(row)
	var parts: Array[String] = []
	for k in _query:
		if str(_query[k]) != "":
			parts.append("%s=%s" % [k, str(_query[k]).uri_encode()])
	var r := await Net.get_json("/api/market?" + "&".join(parts))
	if _stale(box):
		return
	if int(r.status) != 200:
		box.add_child(UI.label(Net.error_text(r), 0, UI.BAD))
		return
	var d: Dictionary = r.data
	_mail_n = int(d["mail"])
	var list := UI.vbox(3)
	if (d["listings"] as Array).is_empty():
		list.add_child(Kit.note("Nessun annuncio con questi filtri. Se cerchi qualcosa di preciso, lascia una richiesta d'acquisto."))
	for l in d["listings"]:
		list.add_child(_listing(l))
	box.add_child(UI.scroll(list))
	var foot := UI.hbox(6)
	foot.add_child(Kit.note("%d annunci · chi vende paga il %d%% sul ricavo" % [int(d["total"]), int(d["fee_pct"])]))
	if int(d["pages"]) > 1:
		var page := int(d["page"])
		var prev := UI.button("<", func() -> void: _search("page", page - 1))
		prev.disabled = page == 0
		foot.add_child(prev)
		foot.add_child(UI.label("%d di %d" % [page + 1, int(d["pages"])], 11))
		var next := UI.button(">", func() -> void: _search("page", page + 1))
		next.disabled = page + 1 >= int(d["pages"])
		foot.add_child(next)
	box.add_child(foot)


func _search(field: String, value: Variant) -> void:
	_query[field] = value
	if field != "page":
		_query["page"] = 0
	_draw_page()


func _listing(l: Dictionary) -> Control:
	var id := int(l["id"])
	var g: Dictionary = l["good"]
	var row := UI.hbox(8)
	row.add_child(_good_icon(g, int(l["qty"])))
	var who := str(l["seller"])
	var kind := "[color=#c9a0ff]mercante[/color] " if l.get("merchant") != null else ""
	var text := Kit.rich("%s%s\n[color=#9395a2]%s[/color]\n[color=#9395a2]%s%s · ancora %s[/color]" % [_good_name(g), " ×%d" % int(l["qty"]) if int(l["qty"]) > 1 else "",
		_good_line(g), kind, who, Kit.left(int(l["seconds_left"]))], 0, true)
	text.tooltip_text = _good_tip(g)
	row.add_child(text)
	var act := UI.vbox(2)
	act.size_flags_vertical = Control.SIZE_SHRINK_CENTER
	var pay := UI.hbox(4)
	pay.alignment = BoxContainer.ALIGNMENT_END
	if bool(l["auction"]):
		var bid: Variant = l.get("bid")
		act.add_child(UI.label("Asta: %s" % ("base %s" % Kit.coins(int(l["price"])) if bid == null else "%s, %d offerte%s" % [Kit.coins(int(bid)), int(l["bids"]), " — sei in testa" if bool(l["leading"]) else ""]), 11,
			UI.GOOD if bool(l["leading"]) else UI.MUTED))
		if not bool(l["mine"]):
			var amount := SpinBox.new()
			amount.min_value = int(l["next_bid"])
			amount.max_value = 9999999
			amount.value = int(l["next_bid"])
			pay.add_child(amount)
			pay.add_child(UI.button("Offri", func() -> void: _done(await Net.post_json("/api/market/%d/bid" % id, {"amount": int(amount.value)}))))
			if l.get("buyout") != null:
				pay.add_child(UI.button("Subito %s" % Kit.coins(int(l["buyout"])), func() -> void: _done(await Net.post_json("/api/market/%d/buy" % id, {"qty": int(l["qty"])}), "buy")))
	else:
		act.add_child(UI.label("%s l'uno" % Kit.coins(int(l["price"])) if int(l["qty"]) > 1 else "%s monete" % Kit.coins(int(l["price"])), 0, UI.ACCENT))
		if not bool(l["mine"]):
			var qty := SpinBox.new()
			qty.min_value = 1
			qty.max_value = int(l["qty"])
			qty.value = 1
			if int(l["qty"]) > 1:
				pay.add_child(qty)
			pay.add_child(UI.button("Compra", func() -> void: _done(await Net.post_json("/api/market/%d/buy" % id, {"qty": int(qty.value)}), "buy")))
	if bool(l["mine"]):
		pay.add_child(UI.button("Ritira", func() -> void: _done(await Net.post_json("/api/market/%d/cancel" % id), "unequip")))
	act.add_child(pay)
	row.add_child(act)
	return UI.panel(row, 2)


## Tutto quello che si può vendere: oggetti liberi, gemme, consumabili, materiali.
func _stock() -> Array:
	var out: Array = menu.inventory.get("items", []).duplicate()
	out.sort_custom(Kit.by_rarity)
	return out


func _sell(box: VBoxContainer) -> void:
	var left := UI.vbox(4)
	left.add_child(UI.label("Dal tuo inventario", 11, UI.MUTED))
	left.add_child(Kit.item_grid(_stock(), _good, func(k: String) -> void: _choose(k)))
	left.add_child(UI.label("Materiali", 11, UI.MUTED))
	var mats := HFlowContainer.new()
	mats.add_theme_constant_override("h_separation", 3)
	var c := await Net.get_json("/api/craft")
	if _stale(box):
		return
	var qty_of := {}
	for it in menu.inventory.get("items", []):
		qty_of[str(it["key"])] = int(it["qty"])
	if int(c.status) == 200:
		for m in c.data["materials"]:
			if int(m["qty"]) > 0:
				var key := "m." + str(m["key"])
				qty_of[key] = int(m["qty"])
				mats.add_child(Kit.icon_button("mat_" + str(m["key"]), "common", int(m["qty"]), "%s\nvalore %d" % [m["name"], int(m["price"])], key == _good, func() -> void: _choose(key)))
	left.add_child(mats)
	var right := UI.vbox(6)
	if _good == "" or not qty_of.has(_good) or _price.is_empty():
		right.add_child(Kit.note("Scegli che cosa vendere: vedrai a quanto è andato di recente e il prezzo consigliato."))
	else:
		_sell_form(right, int(qty_of[_good]))
	box.add_child(Kit.columns(left, right, 420))


func _choose(k: String) -> void:
	_good = k
	var r := await Net.get_json("/api/market/price?good=" + k.uri_encode())
	_price = r.data if int(r.status) == 200 else {}
	await _draw_page()


func _sell_form(right: VBoxContainer, have: int) -> void:
	var g: Dictionary = _price["good"]
	if g.get("item") is Dictionary:
		Net.items[_good] = g["item"]
		right.add_child(Kit.card(_good))
	else:
		var row := UI.hbox(8)
		row.add_child(_good_icon(g, have))
		row.add_child(Kit.rich(_good_name(g)))
		right.add_child(row)
	var facts: Array[String] = ["valore di listino %s" % Kit.coins(int(_price["value"]))]
	if _price.get("average") != null:
		facts.append("media delle ultime vendite simili %s (da %s a %s)" % [Kit.coins(int(_price["average"])), Kit.coins(int(_price["low"])), Kit.coins(int(_price["high"]))])
	if _price.get("lowest_open") != null:
		facts.append("il più economico in vendita ora: %s" % Kit.coins(int(_price["lowest_open"])))
	right.add_child(Kit.note("; ".join(facts)))
	var grid := GridContainer.new()
	grid.columns = 2
	var qty := SpinBox.new()
	qty.min_value = 1
	qty.max_value = have
	qty.value = 1
	var price := SpinBox.new()
	price.min_value = 1
	price.max_value = 9999999
	price.value = int(_price["suggested"])
	var hours := UI.option([["6 ore", 6], ["Un giorno", 24], ["Due giorni", 48], ["Tre giorni", 72]], 1)
	var auction := CheckBox.new()
	auction.text = "Vendi all'asta"
	var buyout := SpinBox.new()
	buyout.max_value = 9999999
	buyout.value = 0
	buyout.tooltip_text = "0 = nessun prezzo per comprare subito"
	for f in [["Quantità", qty], ["Prezzo di uno (o base d'asta)", price], ["Durata", hours], ["", auction], ["Compra subito a (solo asta)", buyout]]:
		var l := UI.label(str(f[0]), 11, UI.MUTED)
		l.custom_minimum_size = Vector2(170, 0)
		grid.add_child(l)
		grid.add_child(f[1])
	right.add_child(grid)
	var net := Kit.note("")
	var show := func(_v: Variant = null) -> void:
		var gross := int(price.value) * (1 if auction.button_pressed else int(qty.value))
		net.text = "Incasserai %s monete, tolta la commissione." % Kit.coins(gross - gross * 5 / 100)
	for c in [qty, price]:
		c.value_changed.connect(show)
	auction.toggled.connect(show)
	show.call()
	right.add_child(net)
	var go := UI.button("Pubblica l'annuncio", func() -> void:
		var body := {"good": _good, "qty": int(qty.value), "price": int(price.value), "hours": int(hours.get_selected_metadata()), "auction": auction.button_pressed}
		if auction.button_pressed and int(buyout.value) > 0:
			body["buyout"] = int(buyout.value)
		_good = ""
		if await _done(await Net.post_json("/api/market", body), "coins"):
			_page = "mine"
			_draw_page())
	go.theme_type_variation = "MainButton"
	go.size_flags_horizontal = Control.SIZE_SHRINK_BEGIN
	right.add_child(go)


func _orders(box: VBoxContainer) -> void:
	var r := await Net.get_json("/api/market/orders")
	if _stale(box):
		return
	var list := UI.vbox(3)
	list.add_child(Kit.note("Chi cerca qualcosa versa subito le monete: se hai quel che serve, consegni e incassi all'istante."))
	if int(r.status) == 200:
		if (r.data as Array).is_empty():
			list.add_child(Kit.note("Nessuna richiesta aperta."))
		for o in r.data:
			list.add_child(_order_row(o))
	var form := UI.vbox(5)
	form.add_child(Kit.title("Nuova richiesta"))
	var c := await Net.get_json("/api/craft")
	if _stale(box):
		return
	var wants := []
	if int(c.status) == 200:
		for m in c.data["materials"]:
			wants.append([str(m["name"]), "x.m." + str(m["key"])])
		var bases: Array = c.data["blueprints"]
		for b in bases:
			wants.append([str(b["name"]) + "...", "b." + str(b["code"])])
	var what := UI.option(wants)
	what.clip_text = true
	what.custom_minimum_size = Vector2(230, 0)
	form.add_child(what)
	var more := UI.hbox(4)
	var tier := UI.option([["Ogni materiale", 0], ["Livello 2 o più", 1], ["Livello 3 o più", 2],
		["Livello 4 o più", 3], ["Livello 5 o più", 4], ["Livello 6", 5]], 1)
	var rar := UI.option(Items.RARITY_ORDER.slice(0, 5).map(func(k: String) -> Array: return [Kit.cap(str(Items.RARITY_NAMES[k])), k]), 2)
	more.add_child(tier)
	more.add_child(rar)
	form.add_child(more)
	var refresh_more := func(_i: int = 0) -> void: more.visible = str(what.get_selected_metadata()).begins_with("b.")
	what.item_selected.connect(refresh_more)
	refresh_more.call()
	var nums := UI.hbox(4)
	var qty := SpinBox.new()
	qty.min_value = 1
	qty.max_value = 99
	qty.prefix = "×"
	var price := SpinBox.new()
	price.min_value = 1
	price.max_value = 9999999
	price.value = 20
	price.custom_minimum_size = Vector2(110, 0)
	nums.add_child(qty)
	nums.add_child(price)
	form.add_child(nums)
	form.add_child(Kit.note("Quantità e prezzo di uno, in monete. La somma resta in deposito e torna se la richiesta scade o si annulla."))
	var go := UI.button("Pubblica", func() -> void:
		var want := str(what.get_selected_metadata())
		if want.begins_with("b."):
			want += ".%d.%s" % [int(tier.get_selected_metadata()), rar.get_selected_metadata()]
		_done(await Net.post_json("/api/market/orders", {"want": want, "qty": int(qty.value), "price": int(price.value), "hours": 72})))
	go.theme_type_variation = "MainButton"
	form.add_child(go)
	box.add_child(Kit.columns(form, list, 270))


func _order_row(o: Dictionary) -> Control:
	var id := int(o["id"])
	var row := UI.hbox(8)
	row.add_child(Kit.icon_frame(str(o["icon"]), "common", int(o["qty"])))
	row.add_child(Kit.rich("%s ×%d\n[color=#9395a2]%s · ancora %s[/color]" % [o["text"], int(o["qty"]), o["buyer"], Kit.left(int(o["seconds_left"]))], 0, true))
	row.add_child(UI.label("%s l'uno" % Kit.coins(int(o["price"])), 0, UI.ACCENT))
	if bool(o["mine"]):
		row.add_child(UI.low(UI.button("Annulla", func() -> void: _done(await Net.post_json("/api/market/orders/%d/cancel" % id)))))
	else:
		for g in (o["matches"] as Array).slice(0, 4):
			var key := str(g["key"])
			row.add_child(Kit.icon_button(str(g["icon"]), str(g["rarity"]), 1, "Consegna\n" + _good_tip(g), false, func() -> void:
				_done(await Net.post_json("/api/market/orders/%d/fill" % id, {"good": key, "qty": 1}))))
	return UI.panel(row, 2)


func _mine(box: VBoxContainer) -> void:
	var r := await Net.get_json("/api/market/mine")
	if _stale(box):
		return
	if int(r.status) != 200:
		box.add_child(UI.label(Net.error_text(r), 0, UI.BAD))
		return
	var d: Dictionary = r.data
	var list := UI.vbox(3)
	for part in [["In vendita", "selling"], ["Aste a cui partecipi", "bidding"]]:
		list.add_child(Kit.title(part[0]))
		if (d[part[1]] as Array).is_empty():
			list.add_child(Kit.note("Niente per ora."))
		for l in d[part[1]]:
			list.add_child(_listing(l))
	list.add_child(Kit.title("Le tue richieste"))
	if (d["orders"] as Array).is_empty():
		list.add_child(Kit.note("Niente per ora."))
	for o in d["orders"]:
		list.add_child(_order_row(o))
	list.add_child(Kit.title("Venduti di recente"))
	if (d["sold"] as Array).is_empty():
		list.add_child(Kit.note("Niente per ora."))
	for s in d["sold"]:
		list.add_child(Kit.note("%s ×%d a %s monete l'uno, a %s" % [s["name"], int(s["qty"]), Kit.coins(int(s["price"])), s["buyer"]], Color.WHITE))
	box.add_child(UI.scroll(list))


# ------------------------------------------------------------------ mercanti

func _merchants(box: VBoxContainer) -> void:
	var r := await Net.get_json("/api/merchants")
	if _stale(box):
		return
	if int(r.status) != 200:
		box.add_child(UI.label(Net.error_text(r), 0, UI.BAD))
		return
	var left := UI.vbox(3)
	for m in r.data:
		left.add_child(_merchant_row(m))
	var right := UI.vbox(6)
	if _merchant == "":
		right.add_child(Kit.title("Otto mercanti, otto caratteri"))
		right.add_child(Kit.note("Ognuno compra e vende quel che conosce, cambia merce ogni giorno e ha una borsa che si svuota. Con chi si fida di te i prezzi migliorano e saltano fuori pezzi tenuti da parte. Si può trattare: proposte ridicole consumano la pazienza."))
	elif not _counter.is_empty():
		_draw_counter(right)
	box.add_child(Kit.columns(left, right, 220))


func _merchant_row(m: Dictionary) -> Control:
	var key := str(m["key"])
	var away := int(m["away"]) > 0
	var b := UI.button("", func() -> void: _visit(key))
	b.toggle_mode = true
	b.set_pressed_no_signal(key == _merchant)
	b.disabled = away
	b.custom_minimum_size = Vector2(0, 40)
	b.tooltip_text = "%s\n%s\nTratta: %s" % [m["place"], Kit.folded(str(m["story"])), m["taste"]]
	var row := UI.hbox(4)
	row.mouse_filter = Control.MOUSE_FILTER_IGNORE
	var s := Kit.sprite(str(m["class"]), str(m["people"]), 1)
	s.mouse_filter = Control.MOUSE_FILTER_IGNORE
	if away:
		s.modulate = Color(0.4, 0.4, 0.5)
	row.add_child(s)
	row.add_child(Kit.rich("%s\n[color=#9395a2]%s[/color]" % [m["name"], "in viaggio, torna %s" % ("domani" if int(m["away"]) == 1 else "fra %d giorni" % int(m["away"])) if away else "%s · fiducia %d" % [m["title"], int(m["trust"])]], 0, true))
	(row.get_child(1) as Control).mouse_filter = Control.MOUSE_FILTER_IGNORE
	(row.get_child(1) as Control).size_flags_vertical = Control.SIZE_SHRINK_CENTER
	b.add_child(row)
	UI.full_rect(row)
	row.offset_left = 5
	return b


func _visit(key: String) -> void:
	var r := await Net.get_json("/api/merchants/" + key)
	if int(r.status) != 200:
		menu._say(Net.error_text(r), true)
		return
	_merchant = key
	_counter = r.data
	_deal = []
	Sfx.play("bark")
	await _draw_page()


func _deal_done(r: Dictionary, sound: String) -> void:
	if int(r.status) != 200:
		menu._say(Net.error_text(r), true)
		return
	Sfx.play(sound)
	_counter = r.data["counter"] if r.data.has("counter") else r.data
	await menu.reload_goods()
	_mail_n = int(menu.me.get("mail", 0))
	await _draw_page()


func _draw_counter(right: VBoxContainer) -> void:
	var c := _counter
	var head := UI.hbox(10)
	head.add_child(Kit.face(str(c["class"]), str(c["people"]), 1))
	var col := UI.vbox(2)
	col.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	col.add_child(Kit.rich("[b][color=#f2c75a]%s[/color][/b], %s · %s · [color=#fa8]%s[/color]" % [
		c["name"], c["title"], c["place"], UI.hint(Kit.folded(Kit.cap(str(c["temper"]["desc"]))), str(c["temper"]["name"]))]))
	col.add_child(Kit.rich("«%s»" % c["line"]))
	var facts := UI.hbox(8)
	var need: Variant = c.get("trust_next")
	facts.add_child(UI.label("Fiducia %d" % int(c["trust"]), 11, UI.MUTED))
	facts.add_child(Kit.bar(1.0 if need == null else float(c["trust_points"]) / float(need), 90, Color("66c060")))
	facts.add_child(UI.label("Borsa %s · pazienza %s · merce nuova fra %s" % [Kit.coins(int(c["purse"])), "●".repeat(int(c["patience"])) if int(c["patience"]) > 0 else "finita", Kit.left(int(c["seconds_to_restock"]))], 11, UI.MUTED))
	col.add_child(facts)
	head.add_child(col)
	right.add_child(head)

	right.add_child(Kit.title("In vendita oggi"))
	var goods := HFlowContainer.new()
	goods.add_theme_constant_override("h_separation", 3)
	for s in c["stock"]:
		var i := int(s["index"])
		var g: Dictionary = s["good"]
		var tip := _good_tip(g) + "\n%s monete" % Kit.coins(int(s["price"]))
		var b := Kit.icon_button(str(g["icon"]), str(g["rarity"]), int(s["qty"]), tip, _deal == ["buy", i], func() -> void:
			_deal = ["buy", i]
			_draw_page())
		if int(s["qty"]) == 0:
			b.modulate = Color(0.4, 0.4, 0.45)
		goods.add_child(b)
	right.add_child(goods)
	var ct: Dictionary = c["contract"]
	var crow := UI.hbox(8)
	crow.add_child(Kit.icon_frame(str(ct["icon"]), "common", int(ct["qty"])))
	crow.add_child(Kit.rich("[color=#fc6]Commessa del giorno:[/color] %s ×%d per %s monete e fiducia\n[color=#9395a2]«%s»[/color]" % [ct["text"], int(ct["qty"]), Kit.coins(int(ct["reward"])), ct["line"]], 0, true))
	if bool(ct["done"]):
		crow.add_child(UI.label("Consegnata", 11, UI.GOOD))
	else:
		for m in (ct["matches"] as Array).slice(0, 3):
			var gk := str(m[0]["key"])
			var give := UI.low(UI.button("Consegna", func() -> void: _deal_done(await Net.post_json("/api/merchants/%s/contract" % _merchant, {"good": gk}), "coins")))
			give.tooltip_text = _good_tip(m[0])
			give.disabled = int(m[1]) < int(ct["qty"])
			crow.add_child(give)
	right.add_child(UI.panel(crow, 2))
	if not (c["offers"] as Array).is_empty():
		right.add_child(Kit.title("Comprerebbe da te"))
		var mine := HFlowContainer.new()
		mine.add_theme_constant_override("h_separation", 3)
		mine.add_theme_constant_override("v_separation", 3)
		for o in c["offers"]:
			var g: Dictionary = o["good"]
			var key := str(g["key"])
			mine.add_child(Kit.icon_button(str(g["icon"]), str(g["rarity"]), int(o["qty"]), _good_tip(g) + "\noffre %s" % Kit.coins(int(o["price"])), _deal == ["sell", key], func() -> void:
				_deal = ["sell", key]
				_draw_page()))
		right.add_child(mine)
	if not _deal.is_empty():
		_draw_deal(right, head.get_index() + 1)


## Il bene in trattativa: scheda, prezzo, compra o vendi, controproposta.
func _draw_deal(right: VBoxContainer, at: int) -> void:
	var buying := str(_deal[0]) == "buy"
	var entry: Dictionary = {}
	for s in _counter["stock" if buying else "offers"]:
		if (buying and int(s["index"]) == int(_deal[1])) or (not buying and str(s["good"]["key"]) == str(_deal[1])):
			entry = s
	if entry.is_empty() or int(entry["qty"]) == 0:
		return
	var g: Dictionary = entry["good"]
	var price := int(entry["price"])
	var box := UI.hbox(10)
	if g.get("item") is Dictionary:
		Net.items[str(g["key"])] = g["item"]
		box.add_child(Kit.card(str(g["key"])))
	else:
		box.add_child(_good_icon(g, int(entry["qty"])))
		box.add_child(Kit.rich(_good_name(g)))
	(box.get_child(0) as Control).size_flags_horizontal = Control.SIZE_EXPAND_FILL
	var act := UI.vbox(4)
	act.size_flags_vertical = Control.SIZE_SHRINK_CENTER
	var listed := int(entry.get("list_price", price))
	act.add_child(UI.label(("Chiede %s monete" if buying else "Offre %s monete") % Kit.coins(price), 0, UI.ACCENT))
	if listed != price:
		act.add_child(UI.label("prima %s" % Kit.coins(listed), 11, UI.GOOD))
	var qty := SpinBox.new()
	qty.min_value = 1
	qty.max_value = int(entry["qty"])
	var row := UI.hbox(4)
	if int(entry["qty"]) > 1:
		row.add_child(qty)
	var go := UI.button("Compra" if buying else "Vendi", func() -> void:
		if buying:
			_deal_done(await Net.post_json("/api/merchants/%s/buy" % _merchant, {"index": int(_deal[1]), "qty": int(qty.value)}), "buy")
		else:
			_deal_done(await Net.post_json("/api/merchants/%s/sell" % _merchant, {"good": str(_deal[1]), "qty": int(qty.value)}), "sell"))
	go.theme_type_variation = "MainButton"
	row.add_child(go)
	act.add_child(row)
	var talk := UI.hbox(4)
	var offer := SpinBox.new()
	offer.min_value = 1
	offer.max_value = 9999999
	offer.value = price * 85 / 100 if buying else price * 115 / 100
	talk.add_child(offer)
	var tb := UI.button("Proponi", func() -> void:
		var body := {"offer": int(offer.value)}
		if buying:
			body["index"] = int(_deal[1])
		else:
			body["good"] = str(_deal[1])
		var r := await Net.post_json("/api/merchants/%s/haggle" % _merchant, body)
		_deal_done(r, HAGGLE_SOUND.get(str(r.data.get("outcome", "")) if r.data is Dictionary else "", "haggle")))
	tb.disabled = int(_counter["patience"]) == 0
	talk.add_child(tb)
	act.add_child(talk)
	box.add_child(act)
	var p := UI.panel(box, 4)
	right.add_child(p)
	right.move_child(p, at)


# ------------------------------------------------------------------ emporio

func _shop(box: VBoxContainer) -> void:
	var left := UI.vbox(4)
	left.add_child(Kit.note("Merce comune a prezzo fisso, sempre disponibile. Compra anche i tuoi oggetti, a metà del valore."))
	var by_slot := {}
	for it in Net.items.values():
		if bool(it.get("in_shop", false)):
			by_slot.get_or_add(str(it["slot_key"]), []).append(it)
	for s in Kit.SLOTS + [["bag", "Consumabili"]]:
		if not by_slot.has(s[0]):
			continue
		left.add_child(UI.label(str(s[1]), 11, UI.MUTED))
		left.add_child(Kit.item_grid(by_slot[s[0]], _shop_key, func(k: String) -> void:
			_shop_key = k
			_draw_page()))
	left.add_child(HSeparator.new())
	left.add_child(UI.label("Nel tuo inventario", 11, UI.MUTED))
	left.add_child(Kit.item_grid(_stock(), _shop_key, func(k: String) -> void:
		_shop_key = k
		_draw_page()))
	var right := UI.vbox(6)
	if _shop_key != "":
		var key := _shop_key
		var d := Items.info(key)
		right.add_child(Kit.card(key))
		var who: Array[String] = []
		for c in d.get("classes", []):
			who.append(str(Net.classes.get(c, {}).get("name", c)))
		if who.size() < Net.classes.size():
			right.add_child(Kit.note("Adatto a: " + ", ".join(who)))
		var row := UI.hbox(6)
		if bool(d.get("in_shop", false)):
			var b := UI.button("Compra a %s" % Kit.coins(int(d["price"])), func() -> void:
				if await _done(await Net.post_json("/api/shop/buy", {"item": key}), "buy"):
					menu._say("Acquistato: " + Items.name_of(key)))
			b.theme_type_variation = "MainButton"
			row.add_child(b)
		var have := 0
		for it in menu.inventory.get("items", []):
			if str(it["key"]) == key:
				have = int(it["qty"])
		if have > 0:
			row.add_child(UI.button("Vendi a %s" % Kit.coins(int(d["price"]) / 2), func() -> void:
				var go := func() -> void:
					if await _done(await Net.post_json("/api/shop/sell", {"item": key}), "sell"):
						menu._say("Venduto: " + Items.name_of(key))
				if Items.RARITY_ORDER.find(str(d.get("rarity", "common"))) >= 3:
					Kit.confirm(menu, "Vendere %s?" % Items.name_of(key), "I mercanti e gli altri giocatori pagano quasi sempre di più.", "Vendi", go)
				else:
					go.call()))
			row.add_child(UI.label("ne hai %d" % have, 11, UI.MUTED))
		right.add_child(row)
	else:
		right.add_child(Kit.note("Scegli un oggetto per vederne la scheda."))
	box.add_child(Kit.columns(left, right, 470))


# ------------------------------------------------------------------ posta

func _mail(box: VBoxContainer) -> void:
	var r := await Net.get_json("/api/mail")
	if _stale(box):
		return
	if int(r.status) != 200:
		box.add_child(UI.label(Net.error_text(r), 0, UI.BAD))
		return
	var list := UI.vbox(3)
	var all: Array = r.data
	_mail_n = all.size()
	if all.is_empty():
		list.add_child(Kit.note("Nessun pacco. Qui arrivano gli acquisti, i ricavi delle vendite, i rimborsi delle aste e i trofei delle nemesi."))
	else:
		var b := UI.button("Ritira tutto", func() -> void: _claim([]))
		b.theme_type_variation = "MainButton"
		b.size_flags_horizontal = Control.SIZE_SHRINK_BEGIN
		list.add_child(b)
	for m in all:
		var id := int(m["id"])
		var row := UI.hbox(8)
		for g in m["goods"]:
			row.add_child(_good_icon(g[0], int(g[1])))
		var coins := int(m["coins"])
		row.add_child(Kit.rich("[color=#f2c75a]%s[/color]%s\n[color=#9395a2]%s[/color]" % [m["subject"], "  [color=#fd8]+%s monete[/color]" % Kit.coins(coins) if coins > 0 else "", m["body"]], 0, true))
		row.add_child(UI.low(UI.button("Ritira", func() -> void: _claim([id]))))
		list.add_child(UI.panel(row, 2))
	box.add_child(UI.scroll(list))


func _claim(ids: Array) -> void:
	_done(await Net.post_json("/api/mail/claim", {"ids": ids}), "loot_pick")
