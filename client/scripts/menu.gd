extends Control
## Menu principale: partite, roster (equipaggiamento, classi), negozio, statistiche.

const Items := preload("res://scripts/items.gd")
const UI := preload("res://scripts/ui.gd")
const Sprites := preload("res://scripts/sprites.gd")
const MAX_PARTY := 4
const StatsView := preload("res://scripts/stats_view.gd")
const AdminView := preload("res://scripts/admin_view.gd")
const AchievementsView := preload("res://scripts/achievements_view.gd")
const RosterView := preload("res://scripts/roster_view.gd")
const MarketView := preload("res://scripts/market_view.gd")
const WorkshopView := preload("res://scripts/workshop_view.gd")
const Kit := preload("res://scripts/kit.gd")

var main: Node
var me: Dictionary = {}
var inventory: Dictionary = {}
var _header: Label
var _tabs: TabContainer
var _play: VBoxContainer
var _roster: RosterView
var _market: MarketView
var _craft: WorkshopView
## Schede da ricostruire la prossima volta che si aprono (titolo -> vero).
var _dirty := {}
var _stats: VBoxContainer
var _clan: VBoxContainer
var _season: VBoxContainer
var _tourn: VBoxContainer
var _open_tournament := -1
var _status: Label
var _picked := {}
var _room: Dictionary = {}
var _rooms: Array = []
var _coop: VBoxContainer
var _difficulty := 1
var _war_room: Dictionary = {}
var _wars_box: VBoxContainer
var _my_clan: Dictionary = {}
var _my_role := ""
var _queued := false
var _stats_view: VBoxContainer
var _ach_view: VBoxContainer
var _admin_view: VBoxContainer
## Messaggio del giorno e avviso di manutenzione.
var _notice: Label
var _dialog: Control


func _ready() -> void:
	add_child(main.backdrop("highlands", 0.35))
	var root := UI.vbox(5)
	UI.full_rect(root)
	var m := MarginContainer.new()
	UI.full_rect(m)
	for side in ["left", "right", "top", "bottom"]:
		m.add_theme_constant_override("margin_" + side, 6)
	add_child(m)
	m.add_child(root)

	var head := UI.hbox(6)
	_header = UI.label("", 16)
	_header.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	_header.clip_text = true
	head.add_child(_header)
	var audio := UI.button("Audio: sì" if Sfx.enabled else "Audio: no", func() -> void: pass)
	audio.pressed.connect(func() -> void:
		Sfx.set_enabled(not Sfx.enabled)
		audio.text = "Audio: sì" if Sfx.enabled else "Audio: no")
	head.add_child(audio)
	head.add_child(UI.button("Schermo", func() -> void: main.set_fullscreen(not main.is_fullscreen())))
	head.add_child(UI.button("Account", _account_dialog))
	head.add_child(UI.button("Esci", _logout))
	var bar := UI.panel(head, 0)
	bar.theme_type_variation = "BarPanel"
	root.add_child(bar)
	_notice = UI.label("", 16, UI.ACCENT)
	_notice.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	_notice.visible = false
	root.add_child(_notice)

	_tabs = TabContainer.new()
	_tabs.size_flags_vertical = Control.SIZE_EXPAND_FILL
	root.add_child(_tabs)
	_play = _tab("Gioca")
	_roster = _view(RosterView.new(), "Roster")
	_market = _view(MarketView.new(), "Mercato")
	_craft = _view(WorkshopView.new(), "Bottega")
	_clan = _tab("Clan")
	_season = _tab("Stagione")
	_tourn = _tab("Tornei")
	_stats = _tab("Statistiche")
	_stats_view = StatsView.new()
	_stats.add_child(_stats_view)
	var ach := _tab("Traguardi")
	_ach_view = AchievementsView.new()
	ach.add_child(_ach_view)
	# Cambio di scheda: suono e, per Mercato e Bottega, la musica della bottega.
	_tabs.tab_changed.connect(func(i: int) -> void:
		Sfx.play("ui_tab")
		var title := _tabs.get_tab_title(i)
		Sfx.music("shop" if title in ["Mercato", "Bottega"] else "menu")
		_refresh_tab(title))
	_status = UI.label("", 14, UI.MUTED)
	root.add_child(_status)

	Net.ws_message.connect(_on_ws)
	Sfx.music("menu")
	await _load_catalogs()
	await reload()
	if main.autoplay() and not main.opts.get("autoplay_menu_done", false):
		main.opts["autoplay_menu_done"] = true
		_autoplay()


func _tab(title: String) -> VBoxContainer:
	var v := UI.vbox(8)
	var s := UI.scroll(v)
	s.name = title
	_tabs.add_child(s)
	return v


## Scheda che si impagina da sola (colonne che scorrono per conto loro).
func _view(v: Control, title: String) -> Control:
	v.set("menu", self)
	v.name = title
	v.add_theme_constant_override("separation", 5)
	_tabs.add_child(v)
	return v


## Apre una scheda per titolo e aspetta che sia pronta.
func open_tab(title: String) -> void:
	_dirty[title] = false  # il cambio di scheda non la rifaccia una seconda volta
	for i in _tabs.get_tab_count():
		if _tabs.get_tab_title(i) == title:
			_tabs.current_tab = i
	_dirty[title] = true
	await _refresh_tab(title)


func _refresh_tab(title: String) -> void:
	if not bool(_dirty.get(title, false)):
		return
	_dirty[title] = false
	match title:
		"Gioca": _build_play()
		"Roster": _roster.refresh()
		"Mercato": await _market.refresh()
		"Bottega": await _craft.refresh()
		"Clan": await _build_clan()
		"Stagione": await _build_season()
		"Tornei": await _build_tournaments()
		"Statistiche": await _stats_view.refresh()
		"Traguardi": await _ach_view.refresh()
		"Admin": await _admin_view.refresh()


func _say(text: String, bad := false) -> void:
	if bad:
		Sfx.play("ui_error")
	_status.text = text
	_status.add_theme_color_override("font_color", UI.BAD if bad else UI.MUTED)


func _load_catalogs() -> void:
	if Net.items.is_empty():
		var r := await Net.get_json("/api/items")
		if int(r.status) == 200:
			for it in r.data:
				Net.items[str(it["key"])] = it
	if Net.classes.is_empty():
		var r := await Net.get_json("/api/classes")
		if int(r.status) == 200:
			for c in r.data:
				Net.classes[str(c["key"])] = c


func _ability_name(key: String) -> String:
	for c in Net.classes.values():
		for a in c["innate"] + c["learnable"]:
			if str(a["key"]) == key:
				return str(a["name"])
	return key


func _item_name(key: String) -> String:
	return Items.name_of(key)


## Unità, inventario, monete e posta; le altre schede si rifanno quando si aprono.
func reload_goods() -> bool:
	var r := await Net.get_json("/api/me")
	if int(r.status) != 200:
		_say(Net.error_text(r), true)
		return false
	me = r.data
	var inv := await Net.get_json("/api/inventory")
	inventory = inv.data if int(inv.status) == 200 else {"coins": 0, "items": []}
	# Le schede dell'inventario includono gli oggetti generati.
	for it in inventory.get("items", []):
		Net.items[str(it["key"])] = it
	for i in _tabs.get_tab_count():
		_dirty[_tabs.get_tab_title(i)] = true
	_dirty[_tabs.get_tab_title(_tabs.current_tab)] = false
	_show_header()
	return true


func reload() -> void:
	if not await reload_goods():
		return
	var notes: Array[String] = []
	if bool(me.get("maintenance", false)):
		notes.append("Server in manutenzione: le partite online sono sospese per qualche minuto.")
	if str(me.get("motd", "")) != "":
		notes.append(str(me["motd"]))
	_notice.text = "\n".join(notes)
	_notice.visible = not notes.is_empty()
	if bool(me.get("is_admin", false)) and _admin_view == null:
		var adm := _tab("Admin")
		_admin_view = AdminView.new()
		adm.add_child(_admin_view)
		_dirty["Admin"] = true
	if bool(me.get("in_match", false)):
		# Una connessione nuova riprende il posto: il server risponde con la partita.
		_say("Rientro nella partita in corso...")
		Net.ws_close()
		Net.ws_connect()
	var now := _tabs.get_tab_title(_tabs.current_tab)
	_dirty[now] = true
	await _refresh_tab(now)


func _show_header() -> void:
	var tag := ""
	if me.get("clan") != null:
		tag = "[%s] " % me["clan"]["tag"]
	var title := ""
	if not (me.get("titles", []) as Array).is_empty():
		title = " · «%s»" % me["titles"][0]
	var srat := "—" if me["season"]["rating"] == null else str(int(me["season"]["rating"]))
	_header.text = "%s%s%s · ELO %d · %s: %s · Monete %d" % [tag, me["username"], title, int(me["elo"]),
		me["season"]["name"], srat, int(me["coins"])]
	for i in _tabs.get_tab_count():
		if _tabs.get_child(i) == _market:
			_tabs.set_tab_icon(i, preload("res://scripts/glyphs.gd").icon("mail") if int(me.get("mail", 0)) > 0 else null)
	AchievementsView.toast(self, me.get("new_achievements", []))


## Finestra dell'account: cambio della password e cancellazione dell'account.
func _account_dialog() -> void:
	var box := UI.vbox(5)
	box.add_child(UI.label("Cambia password", 16, UI.ACCENT))
	var old := UI.line_edit("Password attuale", "", true)
	var new1 := UI.line_edit("Nuova password (almeno 8 caratteri)", "", true)
	var new2 := UI.line_edit("Ripeti la nuova password", "", true)
	var msg := UI.label("", 14, UI.MUTED)
	msg.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	msg.custom_minimum_size = Vector2(420, 0)
	for e in [old, new1, new2]:
		box.add_child(e)
	var row := UI.hbox()
	row.add_child(UI.button("Cambia password", func() -> void:
		if new1.text != new2.text:
			msg.text = "Le due password nuove non coincidono"
			return
		var r := await Net.put_json("/api/me/password", {"old": old.text, "new": new1.text})
		if int(r.status) == 200:
			Net.token = str(r.data["token"])
			msg.text = "Password cambiata. Le altre sessioni sono state chiuse."
			for e in [old, new1, new2]:
				e.text = ""
		else:
			msg.text = Net.error_text(r)))
	box.add_child(row)
	box.add_child(HSeparator.new())
	box.add_child(UI.label("Cancella l'account", 16, UI.BAD))
	box.add_child(UI.label("Cancella per sempre account, roster, inventario e statistiche personali. Dal clan esci come con «Lascia».", 14, UI.MUTED))
	var pw := UI.line_edit("Password per confermare", "", true)
	var sure := CheckBox.new()
	sure.text = "Ho capito che non si può annullare"
	box.add_child(pw)
	box.add_child(sure)
	var row2 := UI.hbox()
	row2.add_child(UI.button("Cancella l'account", func() -> void:
		if not sure.button_pressed:
			msg.text = "Spunta la conferma prima di cancellare"
			return
		var r := await Net.request(HTTPClient.METHOD_DELETE, "/api/me", {"password": pw.text})
		if int(r.status) == 200:
			Net.token = ""
			Net.ws_close()
			main.show_login()
		else:
			msg.text = Net.error_text(r)))
	box.add_child(row2)
	box.add_child(msg)
	_dialog = UI.modal(self, "Account di " + str(me.get("username", "")), box)


func _logout() -> void:
	await Net.logout()
	main.show_login()


# ------------------------------------------------------------------ gioca

func _build_play() -> void:
	UI.clear(_play)
	var world := UI.button("Campagna: le Terre di Velmara", func() -> void: main.show_world())
	world.theme_type_variation = "MainButton"
	world.custom_minimum_size = Vector2(0, 32)
	_play.add_child(world)
	_play.add_child(HSeparator.new())
	_play.add_child(UI.label("Scegli fino a %d unità e una modalità." % MAX_PARTY, 16))
	var roster: Array = me["roster"]
	if roster.is_empty():
		_play.add_child(UI.label("Il roster è vuoto: recluta qualcuno nella scheda Roster.", 0, UI.ACCENT))
	var party := HFlowContainer.new()
	party.add_theme_constant_override("h_separation", 4)
	party.add_theme_constant_override("v_separation", 4)
	for u in roster:
		party.add_child(_party_card(u))
	_play.add_child(party)
	var row := UI.hbox()
	row.add_child(UI.button("Contro l'IA (PvE)", func() -> void: _queue("pve")))
	row.add_child(UI.button("Classificata (PvP)", func() -> void: _queue("pvp")))
	row.add_child(UI.button("Annulla coda", _cancel))
	_play.add_child(row)
	_play.add_child(HSeparator.new())
	var local := UI.button("Schermaglia offline (squadre a caso)", func() -> void: main.start_local_battle())
	local.size_flags_horizontal = Control.SIZE_SHRINK_BEGIN
	_play.add_child(local)
	var foes := UI.vbox(4)
	_play.add_child(foes)
	_build_nemeses(foes)


## Un'unità da portare in battaglia: si accende e si spegne con un clic.
func _party_card(u: Dictionary) -> Control:
	var id := int(u["id"])
	var b := UI.button("", func() -> void: pass)
	b.toggle_mode = true
	b.set_pressed_no_signal(_picked.has(id))
	b.custom_minimum_size = Vector2(182, 44)
	var row := UI.hbox(4)
	row.mouse_filter = Control.MOUSE_FILTER_IGNORE
	var s := Kit.sprite(str(u["class"]), str(u["people"]))
	s.mouse_filter = Control.MOUSE_FILTER_IGNORE
	row.add_child(s)
	var on: bool = _picked.has(id)
	var t := Kit.rich("[color=%s]%s[/color]\n[color=#9395a2]%s · Lv %d[/color]" % ["#f2c75a" if on else "#fff", u["name"], u["class_name"], int(u["level"])], 0, true)
	t.mouse_filter = Control.MOUSE_FILTER_IGNORE
	t.size_flags_vertical = Control.SIZE_SHRINK_CENTER
	row.add_child(t)
	b.add_child(row)
	UI.full_rect(row)
	row.offset_left = 5
	b.toggled.connect(func(now: bool) -> void:
		if now and _picked.size() >= MAX_PARTY:
			b.set_pressed_no_signal(false)
			_say("Al massimo %d unità" % MAX_PARTY, true)
			return
		if now:
			_picked[id] = true
		else:
			_picked.erase(id)
		t.text = t.text.replace("#fff" if now else "#f2c75a", "#f2c75a" if now else "#fff"))
	return b


## Avversari sopravvissuti che cercano la rivincita.
func _build_nemeses(box: VBoxContainer) -> void:
	var r := await Net.get_json("/api/nemeses")
	if int(r.status) != 200 or not is_instance_valid(box):
		return
	box.add_child(HSeparator.new())
	box.add_child(Kit.title("Conti in sospeso"))
	if (r.data as Array).is_empty():
		box.add_child(Kit.note("Un nemico che mette al tappeto le tue unità e se ne va vivo può diventare una nemesi: cresce, si ricorda di te e torna a cercarti."))
	for n in r.data:
		var row := UI.hbox(8)
		row.add_child(Kit.sprite(str(n["class"]), str(n["people"]), 1))
		var beaten: bool = n.get("beaten_at") != null
		row.add_child(Kit.rich("[color=%s]%s[/color]  %s Lv %d · %s\n[color=#9395a2]%s Scontri vinti da te %d, da lui %d; tue unità abbattute %d.%s[/color]" % [
			"#888" if beaten else "#ff7b6b", n["name"], n["class_name"], int(n["level"]), UI.hint(str(n["temper_text"]), str(n["temper"])), n["story"],
			int(n["losses"]), int(n["wins"]), int(n["kills"]), " Sconfitto per sempre." if beaten else " Taglia: %s monete." % Kit.coins(int(n["bounty"]))], 0, true))
		box.add_child(UI.panel(row, 2))


func _queue(mode: String) -> void:
	var ids: Array = []
	for u in me["roster"]:
		if _picked.has(int(u["id"])):
			ids.append(int(u["id"]))
	if ids.is_empty():
		_say("Seleziona almeno un'unità", true)
		return
	_queued = true
	Net.ws_send({"type": "queue", "mode": mode, "units": ids})
	_say("Ricerca partita (%s)..." % mode.to_upper())


func _cancel() -> void:
	_queued = false
	Net.ws_send({"type": "cancel"})
	_say("Uscito dalla coda")


func _on_ws(msg: Dictionary, raw: String) -> void:
	if not is_inside_tree():
		return
	match str(msg.get("type", "")):
		"queued":
			_say("In coda: in attesa di un avversario...")
		"matched":
			_queued = false
			main.start_online_battle(msg, raw)
		"error":
			_say(str(msg.get("message", "errore")), true)
		"room":
			_room = msg["room"] if msg.get("room") is Dictionary else {}
			_render_coop()
			if main.autoplay():
				_autoplay_room()
		"war_room":
			_war_room = msg["room"] if msg.get("room") is Dictionary else {}
			_render_war_room()
			if main.autoplay():
				_autoplay_war_room()
		"rooms":
			_rooms = msg.get("rooms", [])
			_render_coop()
			if main.autoplay():
				_autoplay_room()


# ------------------------------------------------------------------ roster

func _result(r: Dictionary, ok_text: String, sound := "ui_confirm") -> bool:
	if int(r.status) == 200:
		Sfx.play(sound)
		_say(ok_text)
		await reload()
		return true
	_say(Net.error_text(r), true)
	return false


func _equip(id: int, keys: Array) -> void:
	await _result(await Net.put_json("/api/roster/%d/equipment" % id, {"items": keys}), "Equipaggiamento aggiornato", "equip")


func _set_bag(id: int, keys: Array) -> void:
	await _result(await Net.put_json("/api/roster/%d/bag" % id, {"items": keys}), "Borsa preparata", "equip")


func _change_class(id: int, cls: String) -> void:
	await _result(await Net.put_json("/api/roster/%d/class" % id, {"class": cls}), "Classe cambiata", "class_change")


func _dismiss(id: int) -> void:
	_picked.erase(id)
	await _result(await Net.delete_json("/api/roster/%d" % id), "Unità congedata", "unequip")


# ------------------------------------------------------------------ automatico

## `--mode=tour`: visita ogni pagina di roster, mercato e bottega, prova le
## operazioni principali e fotografa il risultato.
func _autoplay_tour() -> void:
	var pause := func(t := 0.35) -> void: await get_tree().create_timer(t).timeout
	await pause.call()
	await main.shot("gioca")
	await open_tab("Roster")
	for p in RosterView.PAGES:
		_roster._page = p[1]
		_roster.refresh()
		await pause.call()
		await main.shot("roster_" + str(p[1]))
	_roster._class = "runeblade"
	_roster.refresh()
	await pause.call(0.1)
	await main.shot("roster_classe")
	_roster._unit = 0
	_roster.refresh()
	await pause.call(0.1)
	await main.shot("roster_recluta")
	_roster._unit = -1
	await open_tab("Bottega")
	var gear: Array = _craft._items(["weapon", "armor", "head", "accessory"])
	if not gear.is_empty():
		_craft._item = str(gear[0]["key"])
		await _craft._load_bench()
		_craft._draw_page()
		await pause.call()
		await main.shot("bottega_banco")
		for o in _craft._bench["ops"]:
			if str(o["op"]) in ["temper", "polish"] and o.get("blocked") == null and bool(o["affordable"]):
				await _craft._done(await Net.post_json("/api/craft/work", {"item": _craft._item, "op": o["op"], "arg": o["arg"]}), "forge", true)
				break
		await pause.call()
		await main.shot("bottega_lavorato")
	for p in WorkshopView.PAGES.slice(1):
		_craft._last = []
		_craft._page = p[1]
		_craft._draw_page()
		await pause.call(0.5)
		await main.shot("bottega_" + str(p[1]))
	await open_tab("Mercato")
	for p in MarketView.PEOPLE_PAGES:
		await _market.open("people", p[1])
		if p[1] == "sell" and not inventory["items"].is_empty():
			await _market._choose(str(_market._stock()[0]["key"]))
		await pause.call()
		await main.shot("mercato_" + str(p[1]))
	await _market.open("merchants")
	await pause.call()
	await main.shot("mercato_mercanti")
	var all: Array = (await Net.get_json("/api/merchants")).data
	for m in all:
		if int(m["away"]) == 0:
			await _market._visit(str(m["key"]))
			for st in _market._counter["stock"]:
				if int(st["qty"]) > 0:
					_market._deal = ["buy", int(st["index"])]
			_market._draw_page()
			await pause.call()
			await main.shot("mercante_" + str(m["key"]))
	await _market.open("shop")
	_market._shop_key = "frost_rod"
	_market._draw_page()
	await pause.call()
	await main.shot("mercato_emporio")
	await _market.open("mail")
	await pause.call()
	await main.shot("mercato_posta")
	for t in ["Traguardi", "Clan", "Tornei", "Stagione"]:
		await open_tab(t)
		await pause.call()
		await main.shot(t.to_lower())
	print("TOUR finito")
	get_tree().quit()


## `--mode=affari`: preme davvero i pulsanti di roster, bottega e mercato, uno
## dopo l'altro, e scrive che cosa ha risposto il gioco.
func _autoplay_deals() -> void:
	var press := func(root: Node, text: String, nth := 0) -> void:
		var found := root.find_children("*", "Button", true, false).filter(func(b: Button) -> bool:
			return b.text.begins_with(text) and not b.disabled and b.is_visible_in_tree())
		_status.text = ""
		if found.size() <= nth:
			print("AFFARI %s: pulsante assente" % text)
			return
		if (found[nth] as Button).toggle_mode:
			(found[nth] as Button).button_pressed = true
		(found[nth] as Button).pressed.emit()
		await get_tree().create_timer(0.7).timeout
		var told := _status.text
		if told == "" and _tabs.get_current_tab_control() == _craft and not _craft._last.is_empty():
			told = str(_craft._last[0])
		print("AFFARI %s: %s" % [text, told if told != "" else "fatto"])
	await open_tab("Roster")
	_roster._page = "gear"
	for slot in ["weapon", "armor", "head", "accessory", "bag"]:
		_roster._pick_slot(slot)
		for it in inventory["items"]:
			var d := Items.info(str(it["key"]))
			if str(d["slot_key"]) == slot and (slot == "bag" or str(_roster._u()["class"]) in d["classes"]):
				_roster._item = str(it["key"])
				_roster.refresh()
				await press.call(_roster, "Tasca 1" if slot == "bag" else "Indossa")
				break
	_roster._page = "jobs"
	_roster.refresh()
	for job in [["talents", [1, 2, 0]], ["second", "mender"], ["second", ""]]:
		var ok := await _result(await Net.put_json("/api/roster/%d/job" % _roster._unit, {job[0]: job[1]}), "Aggiornato", "mastery")
		print("AFFARI mestiere %s: %s" % [job, ok])
	_roster._class = "scout"
	_roster.refresh()
	await press.call(_roster, "Passa a questa classe")
	await main.shot("affari_mestieri")
	await open_tab("Bottega")
	_craft._item = "leather"
	await _craft._load_bench()
	_craft._draw_page()
	await main.shot("affari_banco")
	for t in [["gems", "Fondi 3"], ["forge", "Forgia"], ["brew", "×5"]]:
		_craft._page = t[0]
		_craft._draw_page()
		await get_tree().create_timer(0.4).timeout
		await press.call(_craft, t[1], 1 if t[0] == "forge" else 0)
	_craft._page = "transmute"
	for rar in Items.RARITY_ORDER.slice(0, 4):
		_craft._mix.clear()
		for it in _craft._items(["weapon", "armor", "head", "accessory"]):
			for i in int(it["qty"]):
				if _craft._mix.size() < 3 and Items.info(str(it["key"])).get("kind") != null and str(Items.info(str(it["key"]))["rarity"]) == rar:
					_craft._mix.append(str(it["key"]))
		if _craft._mix.size() == 3:
			break
	_craft._draw_page()
	await press.call(_craft, "Trasmuta", 1)
	await main.shot("affari_trasmuta")
	await open_tab("Mercato")
	await _market.open("people", "sell")
	await _market._choose(str(_market._stock()[0]["key"]))
	await press.call(_market, "Pubblica l'annuncio")
	await _market.open("people", "sell")
	await _market._choose("m.metal")
	await press.call(_market, "Pubblica l'annuncio")
	await _market.open("people", "orders")
	await press.call(_market, "Pubblica")
	await main.shot("affari_miei")
	await _market.open("people", "board")
	await main.shot("affari_annunci")
	await press.call(_market, "Offri")
	await press.call(_market, "Compra")
	var open_ones: Array = (await Net.get_json("/api/merchants")).data.filter(func(m: Dictionary) -> bool: return int(m["away"]) == 0)
	await _market.open("merchants")
	await _market._visit(str(open_ones[0]["key"]))
	for st in _market._counter["stock"]:
		if int(st["qty"]) > 0:
			_market._deal = ["buy", int(st["index"])]
	await _market._draw_page()
	await press.call(_market, "Proponi")
	print("AFFARI risposta: ", _market._counter.get("line", ""))
	await main.shot("affari_trattativa")
	await press.call(_market, "Compra")
	print("AFFARI risposta: ", _market._counter.get("line", ""))
	if not (_market._counter["offers"] as Array).is_empty():
		_market._deal = ["sell", str(_market._counter["offers"][0]["good"]["key"])]
		await _market._draw_page()
		await press.call(_market, "Vendi")
		print("AFFARI risposta: ", _market._counter.get("line", ""))
	await _market.open("shop")
	_market._shop_key = "c.pozione.0"
	_market._draw_page()
	await press.call(_market, "Compra a")
	await press.call(_market, "Vendi a")
	await _market.open("mail")
	await get_tree().create_timer(0.4).timeout
	await main.shot("affari_posta")
	await press.call(_market, "Ritira tutto")
	print("AFFARI finiti")
	get_tree().quit()


func _autoplay() -> void:
	if str(main.opts.get("mode", "")) == "tour":
		await _autoplay_tour()
		return
	if str(main.opts.get("mode", "")) == "affari":
		await _autoplay_deals()
		return
	if (me["roster"] as Array).is_empty():
		var i := 0
		for c in ["vanguard", "scout", "arcanist", "mender"]:
			await Net.post_json("/api/roster", {"name": "%s%d" % [me["username"], i], "class": c})
			i += 1
		await reload()
	# Fonda un clan dimostrativo, se possibile.
	if me.get("clan") == null and int(me["coins"]) >= 200 and not (str(main.opts.get("mode", "")) in ["coop", "war"]):
		await Net.post_json("/api/clans", {"name": "Compagnia di " + str(me["username"]), "tag": str(me["username"]).substr(0, 4).to_upper(), "motto": "Pixel e onore"})
		await reload()
	# Compra e equipaggia un oggetto che insegna un'abilità, se possibile.
	for u in me["roster"]:
		if str(u["class"]) == "arcanist" and not ("frost_rod" in u["equipment"]) and int(inventory.get("coins", 0)) >= 350 \
				and not (str(main.opts.get("mode", "")) in ["coop", "war"]):
			await Net.post_json("/api/shop/buy", {"item": "frost_rod"})
			await Net.put_json("/api/roster/%d/equipment" % int(u["id"]), {"items": ["frost_rod", "leather"]})
			await reload()
			break
	# Borsa: una pozione e una bomba per la prima unità, se c'è da spendere.
	var first: Dictionary = me["roster"][0]
	if (first.get("bag", []) as Array).is_empty() and int(inventory.get("coins", 0)) >= 130:
		await Net.post_json("/api/shop/buy", {"item": "c.pozione.0"})
		await Net.post_json("/api/shop/buy", {"item": "c.bomba.0"})
		await Net.put_json("/api/roster/%d/bag" % int(first["id"]), {"items": ["c.pozione.0", "c.bomba.0"]})
		await reload()
	for tab in ["Roster", "Mercato", "Bottega", "Clan", "Stagione", "Tornei", "Statistiche", "Traguardi"]:
		await open_tab(tab)
		await get_tree().create_timer(0.3).timeout
		await main.shot("menu_" + str(tab).to_lower())
	if str(main.opts.get("mode", "")) == "coop":
		await _autoplay_coop_setup()
		return
	if str(main.opts.get("mode", "")) == "war":
		await _autoplay_war_setup()
		return
	if str(main.opts.get("mode", "")) == "campaign":
		main.show_world()
		return
	await open_tab("Gioca")
	var n := 0
	for u in me["roster"]:
		if n < MAX_PARTY:
			_picked[int(u["id"])] = true
			n += 1
	_build_play()
	await main.shot("menu_gioca")
	_queue(str(main.opts.get("mode", "pve")))


## Schermate delle sezioni di statistiche e (per gli admin) del pannello.
func autoplay_stats_shots() -> void:
	await get_tree().create_timer(1.0).timeout
	_account_dialog()
	await get_tree().create_timer(0.4).timeout
	await main.shot("account")
	_dialog.queue_free()
	await open_tab("Traguardi")
	await get_tree().create_timer(0.5).timeout
	await main.shot("traguardi")
	await open_tab("Statistiche")
	for s in StatsView.SECTIONS:
		await _stats_view.show_section(s)
		await get_tree().create_timer(0.4).timeout
		await main.shot("statistiche_" + s.to_lower().replace(" ", "_"))
	var hist: Array = (await Net.get_json("/api/me/matches?limit=1")).data.get("matches", [])
	if not hist.is_empty():
		await _stats_view._detail(int(hist[0]["id"]))
		await get_tree().create_timer(0.4).timeout
		await main.shot("statistiche_dettaglio")
	if _admin_view != null:
		await open_tab("Admin")
		for s in AdminView.SECTIONS:
			await _admin_view.show_section(s)
			await get_tree().create_timer(0.4).timeout
			await main.shot("admin_" + s.to_lower())
		var users: Array = (await Net.get_json("/api/admin/users?limit=1")).data.get("users", [])
		if not users.is_empty():
			await _admin_view._user(int(users[0]["id"]))
			await get_tree().create_timer(0.4).timeout
			await main.shot("admin_utente")


# ------------------------------------------------------------------ clan

func _build_clan() -> void:
	UI.clear(_clan)
	if me.get("clan") != null:
		await _build_my_clan(str(me["clan"]["tag"]), str(me["clan"]["role"]))
		return
	_clan.add_child(UI.label("Non fai parte di un clan. I membri guadagnano punti stagionali per il clan e il 10% di monete in più.", 15))
	for tag in me.get("invites", []):
		var row := UI.hbox()
		row.add_child(UI.label("Invito dal clan [%s]" % tag, 0, UI.ACCENT))
		row.add_child(UI.button("Unisciti", func() -> void: _clan_post("/api/clans/%s/join" % tag, {}, "Benvenuto nel clan")))
		_clan.add_child(row)
	var form := UI.hbox()
	var name_e := UI.line_edit("Nome del clan")
	var tag_e := UI.line_edit("Sigla (2-5)")
	tag_e.custom_minimum_size = Vector2(110, 0)
	var motto_e := UI.line_edit("Motto (facoltativo)")
	var open_cb := CheckBox.new()
	open_cb.text = "Aperto"
	open_cb.button_pressed = true
	for c in [name_e, tag_e, motto_e, open_cb]:
		form.add_child(c)
	form.add_child(UI.button("Fonda (200 monete)", func() -> void:
		_clan_post("/api/clans", {"name": name_e.text, "tag": tag_e.text, "motto": motto_e.text, "open": open_cb.button_pressed}, "Clan fondato")))
	_clan.add_child(form)
	_clan.add_child(HSeparator.new())
	_clan.add_child(UI.label("Clan esistenti (per punti stagionali)", 16))
	var r := await Net.get_json("/api/clans")
	if int(r.status) != 200:
		return
	for c in r.data:
		var tag := str(c["tag"])
		var row := UI.hbox()
		row.add_child(UI.label("[%s] %s — %d membri — %d punti%s" % [tag, c["name"], int(c["members"]), int(c["season_points"]),
			"" if bool(c["open"]) else " — su invito"]))
		if bool(c["open"]):
			row.add_child(UI.button("Unisciti", func() -> void: _clan_post("/api/clans/%s/join" % tag, {}, "Benvenuto nel clan")))
		_clan.add_child(row)


# ------------------------------------------------------------------ missioni cooperative

func _coop_section() -> void:
	_coop = UI.vbox(6)
	_clan.add_child(HSeparator.new())
	_clan.add_child(UI.label("Missioni cooperative", 18, UI.ACCENT))
	_clan.add_child(UI.label("Da 2 a 6 membri del clan contro l'IA: 6 posti divisi fra i giocatori (le unità scelte nella scheda Gioca). Obiettivi: sbaragliare i nemici o abbattere il campione.", 13, UI.MUTED))
	_clan.add_child(_coop)
	_render_coop()
	Net.ws_send({"type": "room_list"})


func _render_coop() -> void:
	if _coop == null or not is_instance_valid(_coop):
		return
	UI.clear(_coop)
	if not _room.is_empty():
		var host := str(_room["host"]) == str(me["username"])
		_coop.add_child(UI.label("Stanza #%d — difficoltà %s — capostanza %s" % [int(_room["id"]), _room["difficulty_name"], _room["host"]], 16))
		for m in _room["members"]:
			_coop.add_child(UI.label("   %s (%d unità)" % [m["username"], int(m["units"])]))
		var row := UI.hbox()
		if host:
			var b := UI.button("Avvia la missione", func() -> void: Net.ws_send({"type": "room_start"}))
			b.disabled = (_room["members"] as Array).size() < int(_room["min_players"])
			row.add_child(b)
		row.add_child(UI.button("Esci dalla stanza", func() -> void: Net.ws_send({"type": "room_leave"})))
		_coop.add_child(row)
		if host and (_room["members"] as Array).size() < int(_room["min_players"]):
			_coop.add_child(UI.label("In attesa di altri membri del clan...", 0, UI.MUTED))
		return
	var row := UI.hbox()
	var diff := UI.option([["Normale", 1], ["Ardua", 2], ["Leggendaria", 3]], _difficulty - 1)
	diff.item_selected.connect(func(i: int) -> void: _difficulty = i + 1)
	row.add_child(diff)
	row.add_child(UI.button("Apri una stanza", func() -> void:
		Net.ws_send({"type": "room_create", "difficulty": _difficulty, "units": _picked_ids()})))
	row.add_child(UI.button("Aggiorna", func() -> void: Net.ws_send({"type": "room_list"})))
	_coop.add_child(row)
	if _rooms.is_empty():
		_coop.add_child(UI.label("Nessuna stanza aperta nel clan.", 0, UI.MUTED))
	for r in _rooms:
		var rid := int(r["id"])
		var rr := UI.hbox()
		rr.add_child(UI.label("Stanza #%d di %s — %s — %d/%d giocatori" % [rid, r["host"], r["difficulty_name"], (r["members"] as Array).size(), int(r["max_players"])]))
		rr.add_child(UI.button("Entra", func() -> void: Net.ws_send({"type": "room_join", "room": rid, "units": _picked_ids()})))
		_coop.add_child(rr)


func _picked_ids() -> Array:
	var ids: Array = []
	for u in me["roster"]:
		if _picked.has(int(u["id"])):
			ids.append(int(u["id"]))
	if ids.is_empty():
		for u in me["roster"]:
			if ids.size() < MAX_PARTY:
				ids.append(int(u["id"]))
	return ids


func _build_my_clan(tag: String, role: String) -> void:
	var r := await Net.get_json("/api/clans/" + tag)
	if int(r.status) != 200:
		_clan.add_child(UI.label(Net.error_text(r), 0, UI.BAD))
		return
	var c: Dictionary = r.data
	_clan.add_child(UI.label("[%s] %s" % [c["tag"], c["name"]], 22, UI.ACCENT))
	if str(c["motto"]) != "":
		_clan.add_child(UI.label("«%s»" % c["motto"], 0, UI.MUTED))
	_clan.add_child(UI.label("Stagione in corso: %d punti, %d vittorie · %s" % [int(c["season_points"]), int(c["season_wins"]),
		"aperto a tutti" if bool(c["open"]) else "su invito"]))
	for h in c["history"]:
		_clan.add_child(UI.label("   Stagione %d: %d punti, posizione %s" % [int(h["number"]), int(h["points"]),
			"—" if h["rank"] == null else str(int(h["rank"]))], 13, UI.MUTED))
	_clan.add_child(HSeparator.new())
	var role_names := {"leader": "Capo", "officer": "Ufficiale", "member": "Membro"}
	for m in c["members"]:
		var row := UI.hbox()
		var uname := str(m["username"])
		row.add_child(UI.label("%s — %s — ELO %d" % [uname, role_names.get(m["role"], m["role"]), int(m["elo"])]))
		if uname != str(me["username"]):
			if role == "leader":
				if str(m["role"]) == "member":
					row.add_child(UI.button("Nomina ufficiale", func() -> void: _clan_post("/api/clans/%s/role" % tag, {"username": uname, "role": "officer"}, "Ruolo aggiornato")))
				elif str(m["role"]) == "officer":
					row.add_child(UI.button("Rendi membro", func() -> void: _clan_post("/api/clans/%s/role" % tag, {"username": uname, "role": "member"}, "Ruolo aggiornato")))
				row.add_child(UI.button("Cedi il comando", func() -> void: _clan_post("/api/clans/%s/role" % tag, {"username": uname, "role": "leader"}, "Comando ceduto")))
			if role == "leader" or (role == "officer" and str(m["role"]) == "member"):
				row.add_child(UI.button("Espelli", func() -> void: _clan_post("/api/clans/%s/kick" % tag, {"username": uname}, "Membro espulso")))
		_clan.add_child(row)
	_clan.add_child(HSeparator.new())
	if role != "member":
		var inv := UI.hbox()
		var who := UI.line_edit("Nome del giocatore da invitare")
		inv.add_child(who)
		inv.add_child(UI.button("Invita", func() -> void: _clan_post("/api/clans/%s/invite" % tag, {"username": who.text.strip_edges()}, "Invito inviato")))
		_clan.add_child(inv)
	if role == "leader":
		var set_row := UI.hbox()
		var motto_e := UI.line_edit("Nuovo motto", str(c["motto"]))
		set_row.add_child(motto_e)
		set_row.add_child(UI.button("Salva motto", func() -> void: _clan_put(tag, {"motto": motto_e.text})))
		set_row.add_child(UI.button("Rendi su invito" if bool(c["open"]) else "Apri a tutti", func() -> void: _clan_put(tag, {"open": not bool(c["open"])})))
		_clan.add_child(set_row)
	var leave := UI.button("Lascia il clan", func() -> void: _clan_post("/api/clans/leave", {}, "Hai lasciato il clan"))
	leave.size_flags_horizontal = Control.SIZE_SHRINK_BEGIN
	_clan.add_child(leave)
	_my_clan = c
	_my_role = role
	_coop_section()
	await _war_section()


func _clan_post(path: String, body: Dictionary, ok: String) -> void:
	await _result(await Net.post_json(path, body), ok)


func _clan_put(tag: String, body: Dictionary) -> void:
	await _result(await Net.put_json("/api/clans/" + tag, body), "Clan aggiornato")


# ------------------------------------------------------------------ stagione

func _build_season() -> void:
	UI.clear(_season)
	var r := await Net.get_json("/api/seasons/current")
	if int(r.status) != 200:
		return
	var s: Dictionary = r.data
	var left := maxi(0, int(s["ends_at"]) - int(Time.get_unix_time_from_system()))
	_season.add_child(UI.label(str(s["name"]), 22, UI.ACCENT))
	_season.add_child(UI.label("Termina tra %d giorni e %d ore. A fine stagione: titoli e monete ai migliori (1° 1000, 2° 600, 3° 400, primi 10: 200, partecipanti: 50) e 300 ai membri del clan vincitore." % [left / 86400, (left % 86400) / 3600]))
	var mine: Dictionary = me["season"]
	if mine["rating"] != null:
		_season.add_child(UI.label("Il tuo punteggio: %d (%d V / %d S)" % [int(mine["rating"]), int(mine["wins"]), int(mine["losses"])], 16, UI.GOOD))
	else:
		_season.add_child(UI.label("Gioca una partita classificata (PvP) per entrare in classifica.", 0, UI.MUTED))
	var t := RichTextLabel.new()
	t.bbcode_enabled = true
	t.fit_content = true
	var txt := "[b]Giocatori[/b]\n"
	for p in s["players"]:
		var ctag := "" if p["clan"] == null else "[%s] " % p["clan"]
		txt += "%d. %s%s — %d (picco %d) · %d V / %d S\n" % [int(p["rank"]), ctag, p["username"], int(p["rating"]), int(p["peak"]), int(p["wins"]), int(p["losses"])]
	txt += "\n[b]Clan[/b]\n"
	for c in s["clans"]:
		txt += "%d. [%s] %s — %d punti\n" % [int(c["rank"]), c["tag"], c["name"], int(c["points"])]
	var hist := await Net.get_json("/api/seasons")
	if int(hist.status) == 200 and (hist.data as Array).size() > 1:
		txt += "\n[b]Stagioni passate[/b]\n"
		for old in hist.data:
			if bool(old["closed"]):
				txt += "%s\n" % old["name"]
	t.text = txt
	_season.add_child(t)


func _autoplay_coop_setup() -> void:
	var tag := str(main.opts.get("clan", "COOP"))
	if me.get("clan") == null:
		if str(main.opts.get("role", "host")) == "host":
			await Net.post_json("/api/clans", {"name": "Compagnia " + tag, "tag": tag, "motto": "Insieme"})
		else:
			for i in 40:
				var r := await Net.post_json("/api/clans/%s/join" % tag, {})
				if int(r.status) == 200:
					break
				await get_tree().create_timer(0.5).timeout
		await reload()
	await open_tab("Clan")
	if str(main.opts.get("role", "host")) == "host":
		Net.ws_send({"type": "room_create", "difficulty": 1, "units": _picked_ids()})
	else:
		Net.ws_send({"type": "room_list"})


var _autoplay_shot_room := false


func _autoplay_room() -> void:
	var host := str(main.opts.get("role", "host")) == "host"
	if host and not _room.is_empty() and (_room["members"] as Array).size() >= int(_room["min_players"]):
		if not _autoplay_shot_room:
			_autoplay_shot_room = true
			await get_tree().create_timer(0.4).timeout
			await main.shot("menu_stanza")
		Net.ws_send({"type": "room_start"})
	elif not host and _room.is_empty():
		if _rooms.is_empty():
			await get_tree().create_timer(0.5).timeout
			Net.ws_send({"type": "room_list"})
		else:
			Net.ws_send({"type": "room_join", "room": int(_rooms[0]["id"]), "units": _picked_ids()})


# ------------------------------------------------------------------ guerre fra clan

func _war_section() -> void:
	_clan.add_child(HSeparator.new())
	_clan.add_child(UI.label("Guerre fra clan", 18, UI.ACCENT))
	_clan.add_child(UI.label("ELO del clan %d · guerre vinte %d, perse %d, pari %d. Le guerre cambiano l'ELO dei clan, non quello personale; il vincitore prende 5 punti stagionali e ogni partecipante monete (200 se vince, 60 se perde)." % [
		int(_my_clan.get("rating", 1000)), int(_my_clan.get("war_wins", 0)), int(_my_clan.get("war_losses", 0)), int(_my_clan.get("war_draws", 0))], 13, UI.MUTED))
	var captain := _my_role != "member"
	if captain:
		var r := await Net.get_json("/api/clans")
		var targets := []
		if int(r.status) == 200:
			for c in r.data:
				if str(c["tag"]) != str(_my_clan["tag"]):
					targets.append(["[%s] %s — ELO %d" % [c["tag"], c["name"], int(c["rating"])], str(c["tag"])])
		if not targets.is_empty():
			var row := UI.hbox()
			var ob := UI.option(targets)
			row.add_child(ob)
			row.add_child(UI.button("Dichiara guerra", func() -> void:
				_clan_post("/api/wars", {"tag": str(ob.get_selected_metadata())}, "Guerra dichiarata")))
			_clan.add_child(row)
	_wars_box = UI.vbox(4)
	_clan.add_child(_wars_box)
	await _render_wars()


func _render_wars() -> void:
	if _wars_box == null or not is_instance_valid(_wars_box):
		return
	UI.clear(_wars_box)
	var r := await Net.get_json("/api/wars")
	if int(r.status) != 200:
		return
	var mine := str(_my_clan.get("tag", ""))
	var captain := _my_role != "member"
	var status_names := {"pending": "in attesa di risposta", "accepted": "accettata: schieratevi", "live": "in corso",
		"done": "conclusa", "declined": "rifiutata", "cancelled": "annullata"}
	for w in r.data:
		var id := int(w["id"])
		var st := str(w["status"])
		var defending := str(w["defender_tag"]) == mine
		var row := UI.hbox()
		var txt := "[%s] contro [%s] — %s" % [w["challenger_tag"], w["defender_tag"], status_names.get(st, st)]
		if st == "done":
			var mine_before: Variant = w["defender_before"] if defending else w["challenger_before"]
			var mine_after: Variant = w["defender_after"] if defending else w["challenger_after"]
			var who := "pareggio" if w["winner_tag"] == null else "vince [%s]" % w["winner_tag"]
			txt += " — %s — ELO clan %d → %d" % [who, int(mine_before), int(mine_after)]
		row.add_child(UI.label(txt))
		if st == "pending" and defending and captain:
			row.add_child(UI.button("Accetta", func() -> void: _clan_post("/api/wars/%d/accept" % id, {}, "Guerra accettata")))
			row.add_child(UI.button("Rifiuta", func() -> void: _clan_post("/api/wars/%d/decline" % id, {}, "Guerra rifiutata")))
		if st == "accepted":
			row.add_child(UI.button("Schierati", func() -> void: Net.ws_send({"type": "war_join", "war": id, "units": _picked_ids()})))
		if st in ["pending", "accepted"] and captain and not (st == "pending" and defending):
			row.add_child(UI.button("Annulla", func() -> void: _clan_post("/api/wars/%d/cancel" % id, {}, "Guerra annullata")))
		_wars_box.add_child(row)
	_render_war_room()


func _render_war_room() -> void:
	if _wars_box == null or not is_instance_valid(_wars_box):
		return
	var old := _wars_box.get_node_or_null("WarRoom")
	if old != null:
		_wars_box.remove_child(old)
		old.queue_free()
	if _war_room.is_empty():
		return
	var box := UI.vbox(4)
	box.name = "WarRoom"
	box.add_child(UI.label("Schieramento della guerra #%d" % int(_war_room["war"]), 16, UI.ACCENT))
	for side in _war_room["sides"]:
		var names: Array[String] = []
		for m in side["members"]:
			names.append("%s (%d)" % [m["username"], int(m["units"])])
		box.add_child(UI.label("[%s] %s — %s — %s" % [side["tag"], side["name"],
			", ".join(names) if not names.is_empty() else "nessuno", "PRONTI" if bool(side["ready"]) else "non pronti"],
			0, UI.GOOD if bool(side["ready"]) else Color.WHITE))
	var row := UI.hbox()
	if _my_role != "member":
		var my_side: Dictionary = {}
		for side in _war_room["sides"]:
			if str(side["tag"]) == str(_my_clan.get("tag", "")):
				my_side = side
		var ready := bool(my_side.get("ready", false))
		row.add_child(UI.button("Non pronti" if ready else "Pronti!", func() -> void: Net.ws_send({"type": "war_ready", "ready": not ready})))
	row.add_child(UI.button("Lascia lo schieramento", func() -> void: Net.ws_send({"type": "war_leave"})))
	box.add_child(row)
	_wars_box.add_child(box)


# Modalità automatica: --mode=war --role=host|guest --clan=SIGLA --enemy=SIGLA
func _autoplay_war_setup() -> void:
	var tag := str(main.opts.get("clan", "LUPI"))
	var enemy := str(main.opts.get("enemy", "CORV"))
	var host := str(main.opts.get("role", "host")) == "host"
	if me.get("clan") == null:
		await Net.post_json("/api/clans", {"name": "Clan " + tag, "tag": tag, "motto": "Alla carica"})
		await reload()
	var war_id := -1
	for i in 120:
		var r := await Net.get_json("/api/wars")
		var wars: Array = r.data if int(r.status) == 200 else []
		var open := wars.filter(func(w: Dictionary) -> bool: return str(w["status"]) in ["pending", "accepted"])
		if host and open.is_empty():
			await Net.post_json("/api/wars", {"tag": enemy})
		elif not host and not open.is_empty() and str(open[0]["status"]) == "pending":
			await Net.post_json("/api/wars/%d/accept" % int(open[0]["id"]), {})
		elif not open.is_empty() and str(open[0]["status"]) == "accepted":
			war_id = int(open[0]["id"])
			break
		await get_tree().create_timer(0.5).timeout
	if war_id < 0:
		main.finish(1, "guerra non avviata")
		return
	await reload()
	await open_tab("Clan")
	Net.ws_send({"type": "war_join", "war": war_id, "units": _picked_ids()})


var _autoplay_war_shot := false


func _autoplay_war_room() -> void:
	if _war_room.is_empty():
		return
	var both := true
	for side in _war_room["sides"]:
		if (side["members"] as Array).is_empty():
			both = false
	if not both:
		return
	for side in _war_room["sides"]:
		if str(side["tag"]) == str(main.opts.get("clan", "")) and bool(side["ready"]):
			return
	if not _autoplay_war_shot and str(main.opts.get("role", "host")) == "host":
		_autoplay_war_shot = true
		await get_tree().create_timer(0.5).timeout
		await main.shot("menu_guerra")
	Net.ws_send({"type": "war_ready", "ready": true})


# ------------------------------------------------------------------ tornei

func _build_tournaments() -> void:
	UI.clear(_tourn)
	_tourn.add_child(UI.label("Tornei fra clan", 20, UI.ACCENT))
	_tourn.add_child(UI.label("Eliminazione diretta: teste di serie per ELO di clan, ogni incontro è una guerra (in caso di pareggio passa il clan con ELO più alto). Campioni: titolo, 500 monete a ogni membro e 15 punti stagionali; finalisti: titolo e 200 monete.", 13, UI.MUTED))
	var clan: Variant = me.get("clan")
	var captain: bool = clan != null and str(clan["role"]) != "member"
	if captain:
		var row := UI.hbox()
		var name_e := UI.line_edit("Nome del torneo")
		var size := UI.option([["4 clan", 4], ["8 clan", 8], ["16 clan", 16]], 1)
		row.add_child(name_e)
		row.add_child(size)
		row.add_child(UI.button("Organizza", func() -> void:
			_tourn_post("/api/tournaments", {"name": name_e.text, "max_clans": int(size.get_selected_metadata())}, "Torneo creato")))
		_tourn.add_child(row)
	var r := await Net.get_json("/api/tournaments")
	if int(r.status) != 200:
		return
	if (r.data as Array).is_empty():
		_tourn.add_child(UI.label("Nessun torneo per ora.", 0, UI.MUTED))
	var names := {"signup": "iscrizioni aperte", "running": "in corso", "done": "concluso", "cancelled": "annullato"}
	for t in r.data:
		var id := int(t["id"])
		var row := UI.hbox()
		var txt := "«%s» — %s — %d/%d clan" % [t["name"], names.get(t["status"], t["status"]), int(t["clans"]), int(t["max_clans"])]
		if t["winner"] != null:
			txt += " — campioni [%s]" % t["winner"]
		row.add_child(UI.label(txt))
		row.add_child(UI.button("Tabellone", func() -> void:
			_open_tournament = id
			_build_tournaments()))
		if captain and str(t["status"]) == "signup":
			row.add_child(UI.button("Iscrivi il clan", func() -> void: _tourn_post("/api/tournaments/%d/join" % id, {}, "Clan iscritto")))
			row.add_child(UI.button("Avvia", func() -> void: _tourn_post("/api/tournaments/%d/start" % id, {}, "Torneo avviato")))
		_tourn.add_child(row)
	if main.autoplay() and _open_tournament < 0 and not (r.data as Array).is_empty():
		_open_tournament = int(r.data[0]["id"])
	if _open_tournament >= 0:
		await _render_bracket(_open_tournament)


func _render_bracket(id: int) -> void:
	var r := await Net.get_json("/api/tournaments/%d" % id)
	if int(r.status) != 200:
		return
	var t: Dictionary = r.data
	_tourn.add_child(HSeparator.new())
	_tourn.add_child(UI.label("Tabellone — «%s»" % t["name"], 18, UI.ACCENT))
	var seeds: Array[String] = []
	for e in t["entries"]:
		seeds.append("%s[%s] (ELO %d)" % ["" if e["seed"] == null else "%d. " % int(e["seed"]), e["tag"], int(e["rating"])])
	_tourn.add_child(UI.label("Iscritti: " + ", ".join(seeds), 13))
	var my_tag := "" if me.get("clan") == null else str(me["clan"]["tag"])
	var cols := UI.hbox(16)
	for round in range(1, int(t["rounds"]) + 1):
		var col := UI.vbox(10)
		var title := "Finale" if round == int(t["rounds"]) else ("Semifinali" if round == int(t["rounds"]) - 1 else "Turno %d" % round)
		col.add_child(UI.label(title, 16, UI.ACCENT))
		for m in t["matches"]:
			if int(m["round"]) != round:
				continue
			var box := UI.vbox(2)
			var a := "—" if m["a"] == null else "[%s]" % m["a"]
			var b := "turno libero" if bool(m["bye"]) else ("—" if m["b"] == null else "[%s]" % m["b"])
			for side in [[a, m["a"]], [b, m["b"]]]:
				var won: bool = m["winner"] != null and side[1] != null and str(side[1]) == str(m["winner"])
				box.add_child(UI.label(str(side[0]), 0, UI.GOOD if won else Color.WHITE))
			# Scadenza dell'incontro, o come si è deciso se non si è giocato.
			if m["winner"] == null and m.get("deadline") != null:
				var left := int(m["deadline"]) - int(Time.get_unix_time_from_system())
				var txt := "scaduto" if left <= 0 else ("scade fra %d h" % (left / 3600) if left >= 3600 else "scade fra %d min" % maxi(1, left / 60))
				box.add_child(UI.label(txt, 14, UI.BAD if left < 6 * 3600 else UI.MUTED))
			elif str(m.get("decided_by", "")) == "forfeit":
				box.add_child(UI.label("a tavolino", 14, UI.MUTED))
			elif str(m.get("decided_by", "")) == "admin":
				box.add_child(UI.label("assegnato da un admin", 14, UI.MUTED))
			if m["war_status"] != null and str(m["war_status"]) == "accepted" and my_tag in [str(m["a"]), str(m["b"])]:
				var war_id := int(m["war_id"])
				box.add_child(UI.button("Schierati", func() -> void: Net.ws_send({"type": "war_join", "war": war_id, "units": _picked_ids()})))
			col.add_child(UI.panel(box, 6))
		cols.add_child(col)
	_tourn.add_child(cols)
	if t["winner"] != null:
		_tourn.add_child(UI.label("Campioni: [%s]" % t["winner"], 20, UI.GOOD))


func _tourn_post(path: String, body: Dictionary, ok: String) -> void:
	await _result(await Net.post_json(path, body), ok)
