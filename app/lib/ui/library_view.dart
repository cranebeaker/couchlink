import 'package:flutter/material.dart';

import '../l10n/l10n.dart';

import '../daemon/models.dart';
import '../theme/tokens.dart';
import 'app_state.dart';
import 'catalog_logic.dart';
import 'icons.dart';
import 'kit.dart';
import 'launch_card.dart';
import 'layouts_ui.dart';
import 'library_games.dart';
import 'profile_files.dart';
import 'sample_data.dart';
import 'shell.dart';

TagKind tagKind(Tier t) => switch (t) {
      Tier.native => TagKind.native,
      Tier.sdk => TagKind.sdk,
      Tier.recipe => TagKind.recipe,
      Tier.tryIt => TagKind.plain,
    };

const _filters = <(String, String)>[('all', 'All'), ('installed', 'On this PC')];

class LibraryView extends StatefulWidget {
  const LibraryView({super.key});

  @override
  State<LibraryView> createState() => _LibraryViewState();
}

/// True when [name] matches the search [query]: every word of it, in any order, ignoring case and punctuation.
bool matchesGameQuery(String name, String query) {
  String norm(String s) => s.toLowerCase().replaceAll(RegExp(r'[^a-z0-9Ѐ-ӿ]+'), ' ');
  final hay = norm(name);
  return norm(query).split(' ').where((w) => w.isNotEmpty).every(hay.contains);
}

class _LibraryViewState extends State<LibraryView> {
  bool _asked = false;
  late final TextEditingController _q = TextEditingController(text: Scope.of(context).ui.libraryQuery);

  @override
  void dispose() {
    _q.dispose();
    super.dispose();
  }

  /// Add a game of the player's own: any program, from any store or none. Couchlink does not ask where it came from.
  Future<void> _addGame(Scope scope) async {
    String? path;
    try {
      path = await scope.ui.pickGame();
    } catch (e) {
      scope.toaster.show(t('Could not open the file: {e}', {'e': e}));
      return;
    }
    if (path == null || !mounted) return;
    final added = await scope.client.addGame(path);
    if (!mounted) return;
    if (added.error != null) {
      scope.toaster.show(added.error!, error: true);
      return;
    }
    scope.ui.selectGame(added.recipe!);
    scope.toaster.show(t('Game added'));
  }

  Future<void> _removeGame(Scope scope, String recipe) async {
    final err = await scope.client.removeGame(recipe);
    if (!mounted) return;
    scope.toaster.show(err ?? t('Removed from Couchlink. Its files stay where they are.'), error: err != null);
  }

  @override
  void didChangeDependencies() {
    super.didChangeDependencies();
    if (_asked) return;
    _asked = true;
    // A game installed since the last look should show up when the Library opens.
    Scope.of(context).client.listGames();
  }

  @override
  Widget build(BuildContext context) {
    final scope = Scope.of(context);
    final ui = scope.ui;
    final c = context.c;
    return ListenableBuilder(
      listenable: Listenable.merge([ui, scope.client]),
      builder: (context, _) {
        final catalog = scope.client.catalog;
        final everyGame = libraryGames(scope.client);
        final all = [for (final g in everyGame) if (matchesGameQuery(g.name, ui.libraryQuery)) g];
        final onlyHere = ui.libraryFilter == 'installed';
        final here = all.where((g) => g.installed).toList();
        final notHere = all.where((g) => !g.installed).toList();
        final picked = pickedGame(scope.client, ui);
        final r = picked != null && picked.installed ? picked : all.where((g) => g.installed).firstOrNull;
        final st = scope.client.state ?? DaemonState.empty;
        final names = [for (final i in st.takenSeats) st.seats[i]!.name];
        final problems = scope.client.gameProblems;
        return ViewFrame(
          child: Column(
            crossAxisAlignment: CrossAxisAlignment.start,
            children: [
              PageHead(
                title: t('Library'),
                subtitle: t('Every game Couchlink can split, yours first. Pick one, then bring in your players.'),
                trailing: Wrap(spacing: 8, runSpacing: 8, crossAxisAlignment: WrapCrossAlignment.center, children: [
                  Container(
                    width: 240,
                    padding: const EdgeInsets.symmetric(horizontal: 12, vertical: 7),
                    decoration: BoxDecoration(color: c.raised, borderRadius: BorderRadius.circular(10), border: Border.all(color: c.hair)),
                    child: Row(children: [
                      CIcon(iconSearch, size: 15, color: c.ink3),
                      const SizedBox(width: 8),
                      Expanded(
                        child: TextField(
                          key: const ValueKey('library-search'),
                          controller: _q,
                          cursorColor: c.accent,
                          onChanged: ui.setLibraryQuery,
                          style: txt(context, size: 14, height: 1.3),
                          decoration: InputDecoration.collapsed(
                            hintText: t('Search {count}', {'count': countGames(everyGame.length)}),
                            hintStyle: txt(context, size: 14, color: c.ink3, height: 1.3),
                          ),
                        ),
                      ),
                    ]),
                  ),
                  for (final (k, l) in _filters) CChip(key: ValueKey('filter-$k'), label: l, selected: ui.libraryFilter == k, onTap: () => ui.setLibraryFilter(k)),
                  CButton(key: const ValueKey('add-game'), label: t('Add a game'), small: true, onTap: () => _addGame(scope)),
                ]),
              ),
              if (r != null)
                Container(
                  decoration: BoxDecoration(color: c.pane, borderRadius: BorderRadius.circular(16), border: Border.all(color: c.hair)),
                  clipBehavior: Clip.antiAlias,
                  child: IntrinsicHeight(
                    child: Row(
                      crossAxisAlignment: CrossAxisAlignment.stretch,
                      children: [
                        SizedBox(width: 280, child: GameArt(colors: r.art, name: r.name, radius: 0, coverUrl: coverFor(catalog, r))),
                        Expanded(
                          child: Padding(
                            padding: const EdgeInsets.fromLTRB(22, 20, 22, 20),
                            child: Column(
                              mainAxisAlignment: MainAxisAlignment.center,
                              crossAxisAlignment: CrossAxisAlignment.start,
                              children: [
                                Text(r.ready ? t('READY TO PLAY') : t('ONE-TIME SETUP NEEDED'), style: txt(context, size: 11, weight: FontWeight.w600, color: r.ready ? c.ink3 : c.warn, ls: .04, height: 1.3)),
                                const SizedBox(height: 10),
                                Text(r.name, style: txt(context, size: 22, weight: FontWeight.w700, display: true, ls: -.02, height: 1.2)),
                                const SizedBox(height: 10),
                                Text(
                                  names.isEmpty ? t('Nobody is seated yet. Bring in your players first.') : t(names.length == 1 ? '{names} is ready to play.' : '{names} are ready to play.', {'names': _join(names)}),
                                  key: const ValueKey('hero-line'),
                                  style: txt(context, size: 13, color: c.ink2),
                                ),
                                const SizedBox(height: 10),
                                Wrap(spacing: 10, runSpacing: 8, crossAxisAlignment: WrapCrossAlignment.center, children: [
                                  CButton(
                                    key: const ValueKey('resume'),
                                    label: names.isEmpty ? t('Choose players') : t('Play with the current seats'),
                                    primary: true,
                                    small: true,
                                    onTap: () {
                                      ui.selectGame(r.id);
                                      playGame(context, r);
                                    },
                                  ),
                                  Tag(r.badge, kind: tagKind(r.tier)),
                                  if (r.id.startsWith('try-own-'))
                                    CButton(key: const ValueKey('remove-game'), label: t('Remove from Couchlink'), small: true, onTap: () => _removeGame(scope, r.id)),
                                ]),
                              ],
                            ),
                          ),
                        ),
                      ],
                    ),
                  ),
                ),
              if (scope.client.games == null)
                _Note(scope.client.gamesError == null
                    ? t('Looking for your games')
                    : t('Couchlink could not get your games yet ({error}). Trying again.', {'error': scope.client.gamesError})),
              if (everyGame.isNotEmpty && all.isEmpty)
                _Note(t('No game matches “{query}”.', {'query': ui.libraryQuery.trim()})),
              if (scope.client.games != null && everyGame.isEmpty)
                _Note(t('Couchlink found no game recipes yet. Add one to the recipes folder and it shows up here.')),
              if (all.isNotEmpty && here.isEmpty && onlyHere)
                _Note(t('None of the games Couchlink supports are on this PC yet. Pick All to see them.')),
              // Your games first, then every other game Couchlink supports that is not on this PC yet.
              for (final (label, games, key) in [
                ('On this PC', [for (final g in here) if (g.tier != Tier.tryIt || g.played) g], 'section-installed'),
                ('Try it: your other games', [for (final g in here) if (g.tier == Tier.tryIt && !g.played) g], 'section-try'),
                if (!onlyHere) ('Not on this PC yet', notHere, 'section-more'),
              ])
                if (games.isNotEmpty) ...[
                  SectionLabel(label, key: ValueKey(key), sub: countGames(games.length)),
                  LayoutBuilder(builder: (context, box) {
                    const gap = 18.0;
                    final cols = ((box.maxWidth + gap) / (168 + gap)).floor().clamp(1, 12);
                    final w = (box.maxWidth - gap * (cols - 1)) / cols;
                    return Wrap(
                      spacing: gap,
                      runSpacing: gap,
                      children: [
                        for (final g in games) SizedBox(width: w, child: _GameCard(game: g, selected: g.id == picked?.id, coverUrl: coverFor(catalog, g))),
                      ],
                    );
                  }),
                ],
              if (problems.isNotEmpty) ...[
                const SizedBox(height: 18),
                _Note(
                  problems.length == 1
                      ? t('One recipe file could not be read: {file}. {error}', {'file': problems.first.file, 'error': problems.first.error})
                      : t('{n} recipe files could not be read: {files}.', {'n': problems.length, 'files': problems.map((p) => p.file).join(', ')}),
                ),
              ],
            ],
          ),
        );
      },
    );
  }
}

/// "Maya", "Maya and Theo", "Maya, Theo and Kai".
String _join(List<String> names) =>
    names.length < 2 ? names.join() : t('{first} and {last}', {'first': names.sublist(0, names.length - 1).join(', '), 'last': names.last});

/// A recipe hint as a sentence: capital first letter, full stop at the end.
String _sentence(String t) {
  final s = t.trim();
  if (s.isEmpty) return s;
  final first = s[0].toUpperCase() + s.substring(1);
  return first.endsWith('.') ? first : '$first.';
}

class _Note extends StatelessWidget {
  const _Note(this.text);
  final String text;

  @override
  Widget build(BuildContext context) {
    return Padding(
      padding: const EdgeInsets.only(bottom: 8),
      child: Text(t(text), style: txt(context, size: 13, color: context.c.ink2, height: 1.4)),
    );
  }
}

class _GameCard extends StatelessWidget {
  const _GameCard({required this.game, required this.selected, this.coverUrl});

  final LibraryGame game;
  final bool selected;
  final String? coverUrl;

  @override
  Widget build(BuildContext context) {
    final c = context.c;
    final ui = Scope.of(context).ui;
    return Pressable(
      key: ValueKey('game-${game.id}'),
      onTap: () => ui.selectGame(game.id, openSheet: true),
      radius: 14,
      semanticLabel: game.installed ? game.name : t('{name}, not installed', {'name': game.name}),
      builder: (context, s) {
        final lift = s.hover || s.focused;
        return Opacity(
          opacity: game.installed ? 1 : .45,
          child: Column(
          crossAxisAlignment: CrossAxisAlignment.start,
          children: [
            AnimatedContainer(
              duration: const Duration(milliseconds: 250),
              curve: const Cubic(.2, .8, .2, 1),
              transform: Matrix4.identity()
                ..translateByDouble(0, lift ? -3 : 0, 0, 1)
                ..scaleByDouble(lift ? 1.015 : 1, lift ? 1.015 : 1, 1, 1),
              transformAlignment: Alignment.center,
              padding: const EdgeInsets.all(3),
              decoration: BoxDecoration(
                borderRadius: BorderRadius.circular(15),
                border: Border.all(color: selected ? c.accent : Colors.transparent, width: 3),
                boxShadow: [BoxShadow(color: Color(lift ? 0x59000000 : 0x40000000), blurRadius: lift ? 30 : 18, offset: Offset(0, lift ? 14 : 6))],
              ),
              child: AspectRatio(aspectRatio: 3 / 4, child: GameArt(colors: game.art, name: game.name, coverUrl: coverUrl)),
            ),
            const SizedBox(height: 8),
            Text(game.name, maxLines: 2, overflow: TextOverflow.ellipsis, style: txt(context, size: 13.5, weight: FontWeight.w600, height: 1.25)),
            const SizedBox(height: 6),
            Wrap(spacing: 6, runSpacing: 4, crossAxisAlignment: WrapCrossAlignment.center, children: [
              Tag(game.badge, kind: tagKind(game.tier)),
              if (game.controls) const Tag('Pad controls'),
              Text(game.installed ? (game.minPlayers == game.maxPlayers ? countPlayers(game.minPlayers) : t('{min} to {max} players', {'min': game.minPlayers, 'max': game.maxPlayers})) : t('Not installed'), style: txt(context, size: 12, color: c.ink2, height: 1.3)),
            ]),
          ],
        ),
        );
      },
    );
  }
}

/// Slide-over with the details of the chosen game.
class GameSheet extends StatefulWidget {
  const GameSheet({super.key});

  @override
  State<GameSheet> createState() => _GameSheetState();
}

class _GameSheetState extends State<GameSheet> {
  LibraryGame? _last;

  @override
  Widget build(BuildContext context) {
    final scope = Scope.of(context);
    final ui = scope.ui;
    final c = context.c;
    return ListenableBuilder(
      listenable: Listenable.merge([ui, scope.client]),
      builder: (context, _) {
        final open = ui.sheetGameId != null;
        if (open) {
          final found = libraryGames(scope.client).where((x) => x.id == ui.sheetGameId).firstOrNull;
          if (found != null) _last = found;
        }
        final g = _last;
        if (g == null) return const SizedBox.shrink();
        final how = switch (g.tier) {
          Tier.native => t('Couchlink starts the game once, gives it the controllers in seat order and keeps other devices away from it.'),
          Tier.sdk => t('The mod talks to Couchlink: each copy learns its seat, its controller and its part of the screen, then joins the host by itself.'),
          Tier.recipe => t('A community recipe tells Couchlink how to run separate copies, keep their saves apart and connect them over a pretend LAN.'),
          Tier.tryIt when g.played => t('No recipe yet, but players report that it works. Couchlink starts one copy per player with safe defaults.'),
          Tier.tryIt =>
            'No recipe yet. Couchlink starts one copy per player with safe defaults: separate windows, each player\u2019s own controller, single-instance checks lifted. The copies then meet through the game\u2019s own multiplayer, which works best when every extra player has their own Steam account (Players, Steam).',
        };
        return LayoutBuilder(builder: (context, box) {
          final w = box.maxWidth < 380 ? box.maxWidth : 380.0;
          return Stack(children: [
            // A click anywhere outside the sheet closes it.
            if (open)
              Positioned.fill(
                child: GestureDetector(key: const ValueKey('sheet-outside'), behavior: HitTestBehavior.opaque, onTap: ui.closeSheet),
              ),
            Align(
            alignment: Alignment.centerRight,
            child: IgnorePointer(
              ignoring: !open,
              child: AnimatedSlide(
                duration: const Duration(milliseconds: 350),
                curve: const Cubic(.2, .8, .2, 1),
                offset: open ? Offset.zero : const Offset(1.05, 0),
                child: SizedBox(
                  key: const ValueKey('game-sheet'),
                  width: w,
                  height: box.maxHeight,
                  child: Glass(
                    sigma: 30,
                    border: Border(left: BorderSide(color: c.hairStrong)),
                    child: Column(
                      children: [
                        SizedBox(
                          height: 200,
                          child: Stack(
                            fit: StackFit.expand,
                            children: [
                              GameArt(colors: g.art, name: g.name, markSize: 30, radius: 0, coverUrl: coverFor(scope.client.catalog, g)),
                              Positioned(
                                top: 12,
                                right: 12,
                                child: RoundX(key: const ValueKey('sheet-close'), label: t('Close'), size: 28, bg: const Color(0x73000000), fg: Colors.white, onTap: ui.closeSheet),
                              ),
                            ],
                          ),
                        ),
                        Expanded(
                          child: SingleChildScrollView(
                            padding: const EdgeInsets.fromLTRB(22, 18, 22, 18),
                            child: Column(
                              crossAxisAlignment: CrossAxisAlignment.start,
                              children: [
                                Wrap(spacing: 8, crossAxisAlignment: WrapCrossAlignment.center, children: [
                                  Tag(g.badge, kind: tagKind(g.tier)),
                                  Text(g.minPlayers == g.maxPlayers ? countPlayers(g.minPlayers) : t('{min} to {max} players', {'min': g.minPlayers, 'max': g.maxPlayers}), style: txt(context, size: 12, color: c.ink3)),
                                ]),
                                const SizedBox(height: 14),
                                Text(g.name, style: txt(context, size: 20, weight: FontWeight.w700, display: true, ls: -.02, height: 1.25)),
                                const SizedBox(height: 14),
                                Text(how, style: txt(context, size: 13, color: c.ink2)),
                                const SizedBox(height: 14),
                                Container(
                                  decoration: BoxDecoration(color: c.pane, borderRadius: BorderRadius.circular(12), border: Border.all(color: c.hair)),
                                  child: Column(children: [
                                    _Fact('How it runs', g.mode, first: true),
                                    if (g.saves.isNotEmpty) _Fact('Saves', g.saves),
                                    _Fact('Connection', g.net),
                                    if (!g.installed) _Fact('On this PC', t('Not installed')),
                                  ]),
                                ),
                                if (g.tier == Tier.tryIt && g.installed) _ProgramPicker(key: ValueKey('program-${g.id}'), recipe: g.id),
                                if (g.overlay != null) _GameSettings(key: ValueKey('settings-${g.id}'), recipe: g.id, overlay: g.overlay!),
                                if (g.installed && g.steam != null) _SteamChoice(key: ValueKey('steam-choice-${g.id}'), game: g),
                                if (g.installed) GameLayoutPin(key: ValueKey('layout-pin-${g.id}'), recipe: g.id, game: g.name),
                                if (g.setup.isNotEmpty) ...[
                                  const SizedBox(height: 18),
                                  Text(t('Before your first game'), key: const ValueKey('sheet-setup'), style: txt(context, size: 13, weight: FontWeight.w600)),
                                  const SizedBox(height: 8),
                                  for (final (i, step) in g.setup.indexed)
                                    Padding(
                                      padding: const EdgeInsets.only(bottom: 8),
                                      child: Row(crossAxisAlignment: CrossAxisAlignment.start, children: [
                                        Padding(
                                          padding: const EdgeInsets.only(top: 3),
                                          child: Container(
                                            key: ValueKey('setup-$i-${step.done ? 'done' : 'todo'}'),
                                            width: 12,
                                            height: 12,
                                            decoration: BoxDecoration(
                                              shape: BoxShape.circle,
                                              color: step.done ? c.ok : null,
                                              border: Border.all(color: step.done ? c.ok : c.ink3, width: 1.5),
                                            ),
                                          ),
                                        ),
                                        const SizedBox(width: 8),
                                        Expanded(child: Text(_sentence(step.text), style: txt(context, size: 13, color: step.done ? c.ink3 : c.ink2))),
                                      ]),
                                    ),
                                  Text(t('Only once: Couchlink remembers it for every game after this.'), style: txt(context, size: 12, color: c.ink3)),
                                ],
                                if (g.tips.isNotEmpty) ...[
                                  const SizedBox(height: 18),
                                  Text(t('How to play'), key: const ValueKey('sheet-tips'), style: txt(context, size: 13, weight: FontWeight.w600)),
                                  const SizedBox(height: 8),
                                  for (final tip in g.tips)
                                    Padding(
                                      padding: const EdgeInsets.only(bottom: 6),
                                      child: Row(crossAxisAlignment: CrossAxisAlignment.start, children: [
                                        Padding(padding: const EdgeInsets.only(top: 7), child: Container(width: 4, height: 4, decoration: BoxDecoration(color: c.ink3, shape: BoxShape.circle))),
                                        const SizedBox(width: 9),
                                        Expanded(child: Text(t(tip), style: txt(context, size: 13, color: c.ink2, height: 1.45))),
                                      ]),
                                    ),
                                ],
                                if (g.installs.isNotEmpty) ...[
                                  const SizedBox(height: 12),
                                  Text(t('Couchlink adds'), style: txt(context, size: 12, weight: FontWeight.w600, color: c.ink3)),
                                  const SizedBox(height: 4),
                                  for (final m in g.installs)
                                    Padding(
                                      padding: const EdgeInsets.only(bottom: 4),
                                      child: Wrap(spacing: 6, crossAxisAlignment: WrapCrossAlignment.center, children: [
                                        Text('${m.name} (${m.license})', style: txt(context, size: 12, color: c.ink2)),
                                        MouseRegion(
                                          cursor: SystemMouseCursors.click,
                                          child: GestureDetector(
                                            key: ValueKey('install-source-${m.name}'),
                                            onTap: () => scope.ui.openUrl(Uri.parse(m.source)),
                                            child: Text(m.source.replaceFirst('https://', ''), style: txt(context, size: 12, color: c.accent).copyWith(decoration: TextDecoration.underline, decorationColor: c.accent)),
                                          ),
                                        ),
                                      ]),
                                    ),
                                ],
                                const SizedBox(height: 14),
                                if (g.installed && !g.ready)
                                  CButton(key: const ValueKey('sheet-recheck'), label: t('I did it, check again'), primary: true, onTap: () => runCmd(context, scope.client.listGames))
                                else if (g.installed)
                                  CButton(key: const ValueKey('sheet-go'), label: t('Choose players'), primary: true, onTap: () => ui.go(AppView.players))
                                else if (g.steamAppId != null) ...[
                                  Text(t('Couchlink could not find this game on this PC. Install it with Steam, then check again.'), style: txt(context, size: 13, color: c.ink2)),
                                  const SizedBox(height: 14),
                                  Wrap(spacing: 10, runSpacing: 10, children: [
                                    CButton(key: const ValueKey('sheet-install'), label: t('Install on Steam'), primary: true, onTap: () => ui.openUrl(steamInstallUri(g.steamAppId!))),
                                    CButton(key: const ValueKey('sheet-recheck'), label: t('Check again'), onTap: () => runCmd(context, scope.client.listGames)),
                                  ]),
                                ] else ...[
                                  Text(t('Couchlink could not find this game on this PC. Install it, then check again.'), style: txt(context, size: 13, color: c.ink2)),
                                  const SizedBox(height: 14),
                                  CButton(key: const ValueKey('sheet-recheck'), label: t('Check again'), primary: true, onTap: () => runCmd(context, scope.client.listGames)),
                                ],
                                if (g.installed && (g.tier == Tier.recipe || g.tier == Tier.sdk)) ...[
                                  const SizedBox(height: 20),
                                  Text(t('Plain split screen'), key: const ValueKey('sheet-plain-title'), style: txt(context, size: 13, weight: FontWeight.w600)),
                                  const SizedBox(height: 6),
                                  Text(
                                    t('Starts the game’s own program, one copy per player, without this recipe’s mods or setup. Use it with another co-op mod you installed yourself, or to play split screen without one.'),
                                    style: txt(context, size: 13, color: c.ink2),
                                  ),
                                  const SizedBox(height: 10),
                                  CButton(
                                    key: const ValueKey('sheet-plain'),
                                    label: t('Start without the recipe'),
                                    onTap: () {
                                      ui.closeSheet();
                                      playGame(context, g, plain: true);
                                    },
                                  ),
                                ],
                              ],
                            ),
                          ),
                        ),
                      ],
                    ),
                  ),
                ),
              ),
            ),
          ),
          ]);
        });
      },
    );
  }
}

/// Whether a game needs Steam, in its sheet: automatic, needed (Couchlink opens your Steam and every player's own
/// before the copies start) or not needed; and the way to start it from Steam or a launcher.
class _SteamChoice extends StatelessWidget {
  const _SteamChoice({super.key, required this.game});

  final LibraryGame game;

  @override
  Widget build(BuildContext context) {
    final c = context.c;
    final scope = Scope.of(context);
    // Goldberg and every-player-on-their-own-account games keep how their recipe uses Steam.
    final fixed = (game.steam == 'goldberg' && !game.canSeparate) || game.steam == 'accounts';
    final choice = game.steamChoice ?? 'auto';
    final needs = game.steam == 'shared' || game.steam == 'accounts';
    final text = switch (choice) {
      'needed' => t('When a session starts, Couchlink opens your Steam and the Steam of every player with their own account, and waits until they are signed in.'),
      'not_needed' => t('Steam stays out of it: no Steam is opened and every copy runs as it is.'),
      'separate' => t('Every copy gets a Steam identity of its own on this PC, so players can join each other without a second Steam account. Pick it when a second player cannot join the first. Online servers that check Steam accounts will refuse these copies.'),
      _ => needs
          ? t('Couchlink found this is a Steam game, so it opens your Steam and every player’s own when a session starts.')
          : t('Couchlink found no Steam in this game. Pick Needed if it only runs with Steam.'),
    };
    return Padding(
      padding: const EdgeInsets.only(top: 18),
      child: Column(crossAxisAlignment: CrossAxisAlignment.start, children: [
        Text(t('Steam'), key: const ValueKey('sheet-steam'), style: txt(context, size: 13, weight: FontWeight.w600)),
        const SizedBox(height: 8),
        if (!fixed) ...[
          Seg<String>(
            keyPrefix: 'steam-choice',
            options: [
              ('auto', 'Automatic'),
              ('needed', 'Needed'),
              ('not_needed', 'Not needed'),
              if (game.canSeparate) ('separate', 'One per player'),
            ],
            value: choice,
            onChanged: (v) async {
              final err = await scope.client.setGameSteam(game.recipe, v == 'auto' ? null : v);
              if (err != null) scope.toaster.show(err, error: true);
            },
          ),
          const SizedBox(height: 6),
          Text(text, style: txt(context, size: 12, color: c.ink3, height: 1.35)),
          const SizedBox(height: 10),
        ],
        CButton(
          key: const ValueKey('sheet-launchers'),
          label: t('Start from other apps'),
          small: true,
          leading: CIcon(iconExternal, size: 13, color: c.ink, strokeWidth: 1.8),
          onTap: () => scope.ui.openLaunchers(game.recipe),
        ),
      ]),
    );
  }
}

/// A game's own settings in its sheet. The in-game overlay (Shift+Tab) is the first; only games on Steam (the emulator or
/// real Steam) have one, so the section is not there for the others.
class _GameSettings extends StatelessWidget {
  const _GameSettings({super.key, required this.recipe, required this.overlay});

  final String recipe;
  final bool overlay;

  @override
  Widget build(BuildContext context) {
    final c = context.c;
    final scope = Scope.of(context);
    return Padding(
      padding: const EdgeInsets.only(top: 18),
      child: Column(crossAxisAlignment: CrossAxisAlignment.start, children: [
        Text(t('Game settings'), key: const ValueKey('sheet-game-settings'), style: txt(context, size: 13, weight: FontWeight.w600)),
        const SizedBox(height: 8),
        Row(children: [
          Expanded(
            child: Wrap(spacing: 8, runSpacing: 4, crossAxisAlignment: WrapCrossAlignment.center, children: [
              Text(t('In-game overlay (Shift+Tab)'), style: txt(context, size: 13, weight: FontWeight.w600, color: c.ink2)),
              const Tag('Experimental', key: ValueKey('overlay-tag')),
            ]),
          ),
          Switch(
            key: const ValueKey('game-overlay'),
            value: overlay,
            onChanged: (on) async {
              final err = await scope.client.setGameOverlay(recipe, on);
              if (err != null) scope.toaster.show(err, error: true);
            },
          ),
        ]),
        const SizedBox(height: 4),
        Text(
          t('Each player’s copy gets an overlay on Shift+Tab: friends, invites and achievements, for that player only. A few games crash with it; turn it off if yours does.'),
          style: txt(context, size: 12, color: c.ink3, height: 1.35),
        ),
        const SizedBox(height: 4),
        Text(t('Changing it takes effect from the next start.'), style: txt(context, size: 11, color: c.ink3, height: 1.35)),
      ]),
    );
  }
}

/// Which program a "Try it" game starts, with a way to pick another when Couchlink found the wrong one.
class _ProgramPicker extends StatefulWidget {
  const _ProgramPicker({super.key, required this.recipe});

  final String recipe;

  @override
  State<_ProgramPicker> createState() => _ProgramPickerState();
}

class _ProgramPickerState extends State<_ProgramPicker> {
  GamePrograms? _p;
  bool _open = false;
  bool _busy = false;

  @override
  void didChangeDependencies() {
    super.didChangeDependencies();
    if (_p == null) _load();
  }

  Future<void> _load() async {
    final r = await Scope.of(context).client.gamePrograms(widget.recipe);
    if (!mounted) return;
    setState(() => _p = r.programs);
  }

  Future<void> _use(String? exe) async {
    final scope = Scope.of(context);
    setState(() => _busy = true);
    final err = await scope.client.setGameProgram(widget.recipe, exe);
    if (!mounted) return;
    _busy = false;
    _open = false;
    if (err != null) {
      scope.toaster.show(err, error: true);
      setState(() {});
      return;
    }
    await _load();
    if (!mounted) return;
    scope.toaster.show(exe == null ? t('Couchlink picks the program again.') : t('This game now starts {exe}.', {'exe': _p?.current ?? exe}));
  }

  Future<void> _browse() async {
    final path = await pickGameWithDialog(folder: _p?.folder, confirm: t('Use'));
    if (path != null) await _use(path);
  }

  @override
  Widget build(BuildContext context) {
    final c = context.c;
    final p = _p;
    if (p == null) return const SizedBox.shrink();
    return Padding(
      padding: const EdgeInsets.only(top: 18),
      child: Column(crossAxisAlignment: CrossAxisAlignment.start, children: [
        Text(t('Program'), key: const ValueKey('sheet-program'), style: txt(context, size: 13, weight: FontWeight.w600)),
        const SizedBox(height: 6),
        Row(children: [
          Expanded(child: Text(p.current, key: const ValueKey('program-current'), style: txt(context, size: 13, color: c.ink2))),
          const SizedBox(width: 10),
          CButton(key: const ValueKey('program-change'), label: _open ? t('Close') : t('Change'), small: true, onTap: _busy ? null : () => setState(() => _open = !_open)),
        ]),
        const SizedBox(height: 4),
        Text(
          p.picked ? t('You picked this one.') : t('Couchlink found this one. Wrong program? Pick the game\u2019s own.'),
          style: txt(context, size: 12, color: c.ink3),
        ),
        if (_open) ...[
          const SizedBox(height: 10),
          Container(
            decoration: BoxDecoration(color: c.pane, borderRadius: BorderRadius.circular(12), border: Border.all(color: c.hair)),
            child: Column(children: [
              for (final (i, exe) in p.choices.indexed)
                MouseRegion(
                  cursor: SystemMouseCursors.click,
                  child: GestureDetector(
                    key: ValueKey('program-choice-$i'),
                    behavior: HitTestBehavior.opaque,
                    onTap: _busy || exe == p.current ? null : () => _use(exe),
                    child: Container(
                      width: double.infinity,
                      padding: const EdgeInsets.symmetric(horizontal: 14, vertical: 9),
                      decoration: BoxDecoration(border: i == 0 ? null : Border(top: BorderSide(color: c.hair))),
                      child: Text(exe, style: txt(context, size: 13, weight: exe == p.current ? FontWeight.w600 : FontWeight.w400, color: exe == p.current ? c.accent : c.ink2)),
                    ),
                  ),
                ),
            ]),
          ),
          const SizedBox(height: 10),
          Wrap(spacing: 10, runSpacing: 8, children: [
            CButton(key: const ValueKey('program-browse'), label: t('Pick a file'), small: true, onTap: _busy ? null : _browse),
            if (p.picked) CButton(key: const ValueKey('program-auto'), label: t('Let Couchlink pick'), small: true, onTap: _busy ? null : () => _use(null)),
          ]),
        ],
      ]),
    );
  }
}

class _Fact extends StatelessWidget {
  const _Fact(this.label, this.value, {this.first = false});

  final String label;
  final String value;
  final bool first;

  @override
  Widget build(BuildContext context) {
    final c = context.c;
    return Container(
      padding: const EdgeInsets.symmetric(horizontal: 14, vertical: 10),
      decoration: BoxDecoration(border: first ? null : Border(top: BorderSide(color: c.hair))),
      child: Row(
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          Text(t(label), style: txt(context, size: 13, color: c.ink2, height: 1.35)),
          const SizedBox(width: 12),
          Expanded(child: Text(t(value), textAlign: TextAlign.right, style: txt(context, size: 13, weight: FontWeight.w500, height: 1.35))),
        ],
      ),
    );
  }
}
