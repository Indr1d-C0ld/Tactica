extends Control
## Schermata di accesso.

const UI := preload("res://scripts/ui.gd")
const TitleScene := preload("res://scripts/title_scene.gd")

var main: Node
var _server: LineEdit
var _user: LineEdit
var _pass: LineEdit
var _status: Label


func _ready() -> void:
	add_child(TitleScene.new())
	var box := UI.vbox(6)
	var logo := TextureRect.new()
	logo.texture = load("res://assets/ui/logo.png")
	logo.position = Vector2(36, 30)
	add_child(logo)
	box.add_child(UI.label("Gioco tattico a turni", 0, UI.ACCENT))
	var win := UI.panel(box)
	win.position = Vector2(36, 92)
	add_child(win)
	_server = UI.line_edit("Server", Net.base_url)
	_user = UI.line_edit("Nome utente", Net.username)
	_pass = UI.line_edit("Password", "", true)
	_pass.text_submitted.connect(func(_t: String) -> void: _auth(false))
	for e in [_server, _user, _pass]:
		box.add_child(e)
	var row := UI.hbox()
	row.add_child(UI.button("Accedi", func() -> void: _auth(false)))
	row.add_child(UI.button("Registrati", func() -> void: _auth(true)))
	box.add_child(row)
	box.add_child(HSeparator.new())
	box.add_child(UI.button("Schermaglia offline contro l'IA", func() -> void: main.start_local_battle()))
	box.add_child(UI.label("Password dimenticata? Chiedi a un amministratore del server di reimpostarla.", 12, UI.MUTED))
	_status = UI.label("", 14, UI.BAD)
	_status.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	_status.custom_minimum_size = Vector2(290, 0)
	box.add_child(_status)
	var full := UI.button("Schermo intero (F11)", func() -> void: main.set_fullscreen(not main.is_fullscreen()))
	box.add_child(full)
	box.add_child(UI.label("Versione %s" % Net.VERSION, 14, UI.MUTED))


func _auth(register: bool) -> void:
	Net.base_url = _server.text.strip_edges().trim_suffix("/")
	_status.text = "Connessione..."
	var err: String = await Net.auth(register, _user.text.strip_edges(), _pass.text)
	if err == "":
		main.show_menu()
	else:
		_status.text = err
