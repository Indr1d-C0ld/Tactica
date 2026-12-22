extends RefCounted
## Icone minuscole (7x7 pixel più il contorno) di status ed elementi, disegnate
## qui sotto pixel per pixel: servono sopra le unità, nelle liste e nei testi.

const INK := {
	"w": Color("ffffff"), "s": Color("b8bccc"), "S": Color("6a6e88"), "k": Color("241c38"),
	"r": Color("ff6a5a"), "R": Color("b8242c"), "o": Color("ffa03c"), "y": Color("ffe066"), "Y": Color("d89a1c"),
	"g": Color("8ce85a"), "G": Color("2f9a3c"), "b": Color("6cb8ff"), "B": Color("2a62d8"),
	"c": Color("b4f4ff"), "p": Color("d69cff"), "P": Color("8440c8"), "n": Color("c08a54"), "N": Color("7a4a28"),
	"m": Color("ff9ac8"),
}

const ART := {
	# Status
	"poison": ["...g...", "..gg...", "..ggg..", ".gwggG.", ".ggggG.", ".gggGG.", "..GGG.."],
	"sleep": ["bbbb...", "..b....", ".b..www", "bbbb.w.", "....w..", "...www.", "......."],
	"silence": [".www...", "wwwww.r", "wwwwwr.", ".wwwr..", "..wrw..", "..r....", ".r....."],
	"slow": ["yyyyyyy", ".Ywwy..", "..yy...", "...y...", "..Yy...", ".Yyyy..", "yyyyyyy"],
	"root": ["..g....", ".gG..g.", "..G.gG.", "..GGG..", ".nNG...", "n.N.n..", "..N..n."],
	"haste": ["....yy.", "...yy..", "..yy...", ".yyyyy.", "...yY..", "..yY...", ".yY...."],
	"aegis": ["bbwwbbb", "bbwwbbB", "bbwwbbB", "wwwwwwB", ".bwwbB.", ".bwwbB.", "..bbB.."],
	"regen": [".mm.mm.", "mwmmmmr", "mmmmmmr", "mmmmmrr", ".mmmrr.", "..mrr..", "...r..."],
	"burden": ["..sss..", "..s.s..", ".sssss.", ".ssssS.", "sssssSS", "ssssSSS", "SSSSSSS"],
	"flight": ["....cc.", "..cccw.", ".ccwww.", "ccwww..", "cwwwc..", ".wwcc..", "..cc..."],
	"burn": ["...r...", "..rr...", ".rro.r.", ".roorr.", "rroyor.", "royyor.", ".oyyo.."],
	"wet": ["...b...", "..bbb..", ".bwbbB.", "bbbbbBB", ".b..b..", "b..b..b", "..b..b."],
	"frozen": ["...c...", ".c.c.c.", "..ccc..", "ccccccc", "..ccc..", ".c.c.c.", "...c..."],
	"blind": ["r.....r", ".rwwwr.", "wwrkrww", "wkkrkkw", ".wrkrw.", ".r...r.", "r.....r"],
	"fury": ["r..r..r", ".r.r.r.", "..rrr..", "rrrorrr", "..rrr..", ".r.r.r.", "r..r..r"],
	"weak": [".SSSS..", ".SssS..", ".SssS..", "SSssSS.", ".SssS..", "..SS...", "......."],
	"broken": ["ss.sss.", "ssk.ssS", "sskkssS", "sskssSS", ".ssksS.", ".sk.S..", "..sS..."],
	"marked": [".rrrrr.", "r..r..r", "r..r..r", "rrrwrrr", "r..r..r", "r..r..r", ".rrrrr."],
	"veil": ["..ppp..", ".pcccp.", "pcw..cp", "pc...cP", "pc...cP", ".pcccP.", "..PPP.."],
	"focus": ["...p...", "...p...", ".p.w.p.", "ppwwwpp", ".p.w.p.", "...p...", "...p..."],
	"doom": [".wwwww.", "wwwwwww", "wkkwkkw", "wkkwkkw", "wwwkwww", ".wwwww.", ".wkwkw."],
	"blight": [".mm.mm.", "mmmkmmr", "mmkmmmr", "mmmkmrr", ".mkmrr.", "..mkr..", "...r..."],
	"shadow": ["..PPP..", ".PPPPP.", "PPwPwPP", "PPPPPPP", "PPPPPPP", "PPPPPPP", "P.PP.PP"],
	# Elementi
	"fire": ["...r...", "..rr...", ".rro.r.", ".roorr.", "rroyor.", "royyor.", ".oyyo.."],
	"ice": ["...w...", "..wcb..", ".wccbb.", "wcccbbB", ".cccbB.", "..cbB..", "...B..."],
	"thunder": ["...yyy.", "..yyy..", ".yyy...", "yyyyyy.", "...yy..", "..yy...", ".yy...."],
	"holy": ["...y...", "...w...", ".y.w.y.", "ywwwwwy", ".y.w.y.", "...w...", "...y..."],
	"water": ["...b...", "..bb...", "..bbb..", ".bwbbB.", "bwbbbBB", "bbbbbBB", ".BBBB.."],
	"earth": ["...n...", "..nnN..", "..nnN..", ".nnnNN.", ".nnNNN.", "nnnNNNN", "NNNNNNN"],
	"wind": ["..ccc..", ".c...c.", "...ccc.", "ccccc..", ".....c.", "cccccc.", "...cc.."],
	"dark": ["..PPP..", ".PkkkP.", "PkkpkkP", "PkpwpkP", "PkkpkkP", ".PkkkP.", "..PPP.."],
	# Segni
	"coin": ["..yyy..", ".yywyY.", "yywyyyY", "yyyyyyY", "yyyyyYY", ".yyyYY.", "..YYY.."],
	"star": ["...y...", "...y...", "yyywyyy", ".ywwyY.", "..yyy..", ".yy.yY.", "yY...YY"],
	"crown": ["y..y..y", "y.yyy.y", "yyywyyy", "yyyyyyY", "yryryrY", "YYYYYYY", "......."],
	"skull": [".wwwww.", "wwwwwww", "wkkwkkw", "wkkwkkw", "wwwkwww", ".wwwww.", ".wkwkw."],
	"mail": ["wwwwwww", "SwwwwwS", "wSwwwSw", "wwSrSww", "wwrRrww", "wwwrwww", "sssssss"],
	"lock": ["..sss..", ".s...s.", ".s...s.", "yyyyyyy", "yyykyyY", "yyykyyY", "YYYYYYY"],
}

static var _cache := {}


## Icona 9x9 col contorno scuro; null se il nome non esiste.
static func icon(name: String) -> ImageTexture:
	if _cache.has(name):
		return _cache[name]
	if not ART.has(name):
		return null
	var img := Image.create(9, 9, false, Image.FORMAT_RGBA8)
	var rows: Array = ART[name]
	for y in 7:
		for x in 7:
			var ch: String = rows[y][x]
			if ch == ".":
				continue
			for o in [Vector2i(0, 1), Vector2i(1, 0), Vector2i(2, 1), Vector2i(1, 2)]:
				var q := Vector2i(x, y) + (o as Vector2i)
				if img.get_pixelv(q).a == 0.0:
					img.set_pixelv(q, Color("140e24"))
	for y in 7:
		for x in 7:
			var ch: String = rows[y][x]
			if ch != ".":
				img.set_pixel(x + 1, y + 1, INK[ch])
	var t := ImageTexture.create_from_image(img)
	_cache[name] = t
	return t
