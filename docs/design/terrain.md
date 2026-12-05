# Terrain

Decided: 2026-09-26; building tiles, capturing and healing tiles 2026-10-22;
deep water and swimming 2026-12-05
Source: ticket 0301 (Nick revisited the player-facing choices of that ticket);
ticket 0037 (house, gate, throne; capturing; healing tiles); ticket 0099
(deep water, who swims)

## Nick's words

> "Idk I didn't even mention terrain defense etc so that's not really already
> mine. The four movement types I'm ok with though."
>
> **Q1. How much rough terrain slows units** (options: heavy like FE GBA /
> light like Three Houses / type-driven like Advance Wars): "1A with tuning. I
> think horses shouldn't be better in every scenario compared to foot units.
> Flyers I guess they'll be late game? Like tier 3+. We can adjust the class
> progression to make that work. But for terrain cost maybe mountains are only
> 3 on foot and maybe horses can climb mountains but it costs like 5. Rest of
> numbers seem ok."
>
> **Q2. Can foot units wade rivers** (wadeable but slow like FE7 / impassable
> / shallow ford like FFT): "2A"
>
> **Q3. What fliers can pass over** (everything but walls like FE GBA /
> slowed by some terrain like Three Houses / everything like Advance Wars):
> "3B but no weather for now just peaks"
>
> **Q4. How good terrain helps in a fight** (avoid and a bit of defence like
> FE GBA / defence only like Advance Wars / minimal like FFT): "1A"
>
> **Q5. Healing tiles** (forts, gates, thrones heal like FE GBA / only your own
> buildings like Advance Wars / none): "2 I think we can defer healing for
> now, since the idea of capturing sounds interesting, but I also don't think
> I ever explicitly signed off on a fort, gate, or throne tile type either."
>
> **Q6. Do fliers get terrain bonuses** (no like FE GBA / yes): "3A"
>
> **Q7. Building tiles** (the FE set: fort, gate, throne, village / buildings
> only later as a capturable layer like Advance Wars / just one "fort" tile
> for now): "we can go w C for now. make a note that we might allow capturing
> later and the other building type tiles might come around then or even
> without capturing. but let's keep it simple for the first playtest."

Ticket 0037 (2026-10-22, after the Chapter 1 playtest; asked with the
question pop-up, mockups of each tile next to the fort in both looks):

> **Which building tiles now** (house, gate, throne, with FE GBA's numbers):
> "House, Gate, Throne" (all three, as recommended)
>
> **Capturing:** "for act 1 I only envision seize, but capture might also
> be another option later. We can leave this part open. However, no
> benefits come from capture, it is just another way to change control
> that might be for a challenging map"
>
> **Healing tiles:** "potentially dedicated heal tiles outside of thrones
> gates and forts. Thrones gates and forts should not heal."
>
> **The looks** (first round: two-letter glyphs such as `⌂⌂`, `ΠΠ`, `ΨΨ`,
> and the bought pictures): "I prefer one tile but the current glyph you
> have for it is 2 glyphs per tile which is a bit visually confusing. Also
> imo the tileset look for the house is too modern/nice looking, these
> should be poor peasant people getting raided they need shittier houses.
> Probably need to buy additional assets for this so we can have some
> ticket scope for good tilesets for this that might bundle a few other
> gaps in our current design." … [gate:] "the archway looks better just bc
> it reminds me of double door but I don't like either that much. The
> tileset here is serviceable, it's not great but not as bad as house." …
> [throne:] "Both suck a lot... is there any other way to get a cleaner
> look or can we graft 2 fonts together into the glyph style?? Also we def
> need a new tileset to complement our existing one if all we got is a
> chair bruh"
>
> [Second round: each building drawn as one picture across the tile's two
> cells, our own glyphs:] "B: lean-to shack", "B: portcullis", "B: crowned
> throne"

## Rules

### Movement types

`foot`, `mounted`, `armored`, `flying` (Nick; the class list in
`progression.md` uses these), and `swimming` for a rider on a swimming
animal (Nick, ticket 0099; *Deep water and who swims*, below).

### Movement costs

Move points to enter one tile; `–` = can't enter. Heavy, Fire Emblem GBA
style: terrain shapes routes (Nick, Q1). Numbers Nick set are **bold**; the
rest are FE GBA values Nick accepted ("rest of numbers seem ok"). All
*tunable*.

| Terrain | Foot | Mounted | Armored | Flying | Swimming |
| ------- | ---- | ------- | ------- | ------ | -------- |
| plain, road, bridge, floor | 1 | 1 | 1 | 1 | 1 |
| forest | 2 | 3 | 2 | 1 | 3 |
| mountain | **3** | **5** | – | 1 | 5 |
| peak | – | – | – | **3** | – |
| fort | 2 | 2 | 2 | 1 | 2 |
| house, gate, throne | 1 | 1 | 1 | 1 | 1 |
| water (shallow) | 5 | – | – | 1 | **1** |
| deep water | – | – | – | 1 | **2** |
| thicket, wall, door | – | – | – | – | – |

The `swimming` column on land is the `mounted` column (it is a rider;
*the agent's starting rule*); its two water costs are Nick's.

- **Horses are not better everywhere** (Nick): mounted units are fastest on
  open ground but pay more than foot units in forest (3 vs 2) and mountains
  (5 vs 3), and can't enter rivers.
- **Rivers** (Nick, Q2): foot units can wade at 5, which usually uses a whole
  turn; mounted and armored units can't enter. Bridges are the normal crossing.
- **Fliers** (Nick, Q3): cost 1 almost everywhere but are slowed by **peaks**
  (3, *Claude's starting value* inside Nick's "slowed by peaks"). No weather
  for now. Walls, doors and thickets still block them (*Claude's starting
  rule*, unchanged by Nick's answers).

### Getting off and back on a horse

Decided: 2026-11-17
Source: ticket 0083 (from Nick's Act 1 playtest, 2026-11-08); built by
0334 (the rules) and 1455 (the menu line and the key); its look by 0089
and 0499

**Nick's words:**

> "We should allow manual dismount and remount for mounted class to avoid
> effectiveness (strategy) -- however, treat like fire emblem does, after
> you make an action you can't take a free action of dismounting or
> remounting."

Asked with Tamsin's numbers (Rider, Mov 7, sword and spear; a Chapter 2
Hound guard's Iron Spear does 15 a hit to her on horseback, 8 on foot).
Of three options for what a rider on foot is, Nick picked **"Three
Houses trade"** (a foot soldier, plus Spd +2 on foot). For when:
**"Before or after moving"**, the Three Houses rule. For who and where:
**"Simplest set"**. The control: **"menu line, with optional, not bound
by default key"**. The look: **"defer glyphs. dont need to block
mechanic on it."**, and yes to MattWalkden's riders on the map.

**The rules:**

- **Who.** Every class whose movement type is `mounted`: Rider, Lancer,
  Outrider, Iron Rider, High Lancer, Juggernaut, Windrunner. Fliers never
  land (they are not `Mounted`, and none is in Act 1).
- **What changes on foot.**
  - **Movement:** the `foot` costs in the table above (forest 2,
    mountains 3, rivers can be waded at 5). Iron Rider and Juggernaut
    keep their `Armored` tag on foot and move as `armored` (no mountains,
    no water).
  - **Mov −2**: Tamsin 7 → 5, a foot soldier's (*tunable*; the −2 for
    the other classes is *the agent's starting value*, from Tamsin's
    7 → 5: Lancer 8 → 6, Iron Rider 6 → 4).
  - **Spd +2** on foot, like Three Houses' cavalry (Tamsin 5 → 7;
    *tunable*).
  - **No `Mounted` tag**, so spears and Unhorse lose their effectiveness
    against her (Nick's point: "to avoid effectiveness").
  - **Unchanged:** her other stats, her weapons (sword and spear), her
    skills (Lance Rush, Charge 1).
- **When.** It's free (it doesn't use up the unit's action), and:
  - **before moving:** she gets off (or on), then moves with the new Mov
    and costs; or
  - **after moving:** she rides (or walks) to a tile, then gets off (or
    on) there; she moves no further but can still attack, use an item or
    wait;
  - **once a turn:** a unit can't change both before and after moving;
  - **never after the unit has acted** (Nick).
  - Getting back on uses the same rules. She can't get on while
    standing where a horse can't go (in a river) (*the agent's starting
    rule*).
- **Where.** Riders still ride indoors (floors cost 1, as today); no tile
  forces anyone off.
- **Enemies** never get off: enemy riders stay mounted, and spears keep
  working on them.
- **Each battle starts mounted**; being on foot doesn't carry over.
- **The control.** One line in the unit's action menu: **Dismount**, or
  **Mount** when on foot, shown only for a mounted class and only when
  it's allowed. It needs no key and works on the Playdate. Also, an
  **optional rebindable action with no default key** (Nick), for
  players who want a shortcut.
- **The look** (`look-and-feel.md`, *Who uses what*). In the picture
  look, a mounted unit's map sprite is MattWalkden's riders (ticket
  0499) and a rider on foot shows today's knight on foot. The glyph
  look's mark and the combat picture on foot are deferred to ticket
  0089 and don't block the mechanic (Nick). Until they're done, a rider
  on foot looks the same as one on a horse in the glyph look and in
  combat.

### Deep water and who swims

Decided: 2026-12-05
Source: ticket 0099 (Nick, after watching a new player play Chapter 1,
2026-11-22); built by 0336

**Nick's words:**

> "We should probably have both shallow and deep water. Shallow crossable
> by what can cross it now w same movement penalties. And deep only by
> flying or swimming units."

Asked on a page with renders of a river with deep stretches, a shallow
ford and a bridge, in the picture look (five questions):

> 1. "new tile, but ch1 keeps the shallow water. and anyway, we would have
>    animated sea too so ch2-5 would also have diff tile"
> 2. "could be another class is mounted / swimming class, this would be a
>    promotion for the base mounted class, maybe it's avail in jade reach
>    for instance, like normally in FE some rider class can choose either
>    flying or more normal riding. the choice would be flying or normal
>    riding + swimming. flying can still cover all terrain but probably
>    normal riding / swimming has some armor advantage or something"
> 3. "I don't like you saying "sea" vs "deep river", sea to me represents
>    deep water in the real world [...] For deep water, I guess, freeze
>    can work same as shallow for now, but I may revisit it"
> 4. "A and some later act 1 and act 2 and act 3 maps" (A: Chapter 2 and
>    the ford skirmish)
> 5. Currents: "probably yes, but not on ch1, at least not yet. Probably
>    better on some real setpiece map like in OoT's Zora River setpiece"

Follow-ups, in the question pop-up: one deep water tile ("the look will be
determined based on the map but should always be animated"); the swimmer
is today's High Lancer ("what is currently known as high lancer can swim
yes. but likely will get a name change to something more thematic like
frog rider or something weird. dont know specifics yet"); its costs ("it
will be riding a swimming animal. so probably shallow 1 / deep 2 makes
most sense").

**The rules:**

- **Two kinds of water, shallow and deep.** Shallow water (`water`) keeps
  every rule it has: foot units wade it at 5, mounted and armored units
  can't enter, fliers pay 1. **Deep water** is one tile wherever it lies,
  a river, a lake, a harbor or open water: only fliers (1) and swimmers
  (2) enter it, +10 avoid, no Def bonus. The tile today called `sea`
  becomes deep water (Nick: sea *is* deep water); there is no separate
  "deep river".
- **Its look is always animated**, and each map's look draws it in its
  own set (Nick). It must read as clearly deeper than shallow water next
  to it. In the glyph look it is drawn as the old sea was, `≈` on the
  darker ground (*the agent's starting rule*; Nick didn't ask for glyph
  renders).
- **Who swims: the High Lancer.** The Lancer's tier-3 choice stays
  **Flier** (flies over everything, Leather armor) or **High Lancer**,
  which now rides a swimming animal: movement type `swimming`, shallow
  water 1, deep water 2, land as a mounted unit. It keeps its Chain armor,
  the armor edge over the Flier Nick asked for. Its name and mount will
  likely change to something more thematic ("frog rider or something
  weird", Nick); open, see below. No Act 1 unit swims or flies, so in
  Act 1 deep water is a wall for the whole army.
- **It is still a rider** (*the agent's starting rules*): it keeps the
  `Mounted` tag (spears and Unhorse are effective), and it can get off
  its mount by the rules above, as a foot unit. It can't get off on deep
  water, where a foot unit can't stand.
- **Ice freezes deep water as it freezes shallow water** (Nick: "for
  now, but I may revisit it"): at once and for the battle, walkable as
  plain by every ground unit; fire melts it back, and a unit that can't
  stand there is bumped off (`magic.md`). A swimmer stays where it is.
- **Where deep water goes** (Nick, Q4):
  - **Chapter 1 keeps its shallow river**, unchanged.
  - **Chapter 2 (Kell's Ford) and the ford skirmish
    (`act1_skirmish_ford`)**: the river is deep except at the ford and
    the bridge, so the ford is the way across on foot.
  - Chapters 3 to 5's open water is deep water already (the renamed
    tile).
  - **Some later Act 1, Act 2 and Act 3 maps**: each map's own ticket
    chooses, with Nick.
- **Currents** (Nick: "probably yes"): river water with a direction that
  carries a unit downstream. **Not on Chapter 1**; kept for a set-piece
  river map, like Ocarina of Time's Zora's River. How far it carries and
  when are decided with that map; it would use the one-way tile rule of
  0338.

**Open, for later:** the High Lancer's new name, mount and look (Nick:
"dont know specifics yet"; ticket 0611); whether ice on deep water
changes (Nick "may revisit"); the currents' rules, with their map
(ticket 0339).

### Terrain combat bonuses

Fire Emblem GBA style (Nick, Q4): good terrain makes a unit harder to hit
(avoid) and adds a little defence. The bonus applies to the unit standing on
the tile, whether it attacks or defends; `defense` adds to both Def and Res.
Numbers are FE GBA values, *tunable*:

| Terrain | Def | Avoid |
| ------- | --- | ----- |
| plain, road, bridge, floor | 0 | 0 |
| forest | +1 | +20 |
| mountain | +2 | +30 |
| peak | +2 | +40 |
| water, deep water | 0 | +10 |
| fort | +2 | +20 |
| house | 0 | +10 |
| gate | +3 | +20 |
| throne | +3 | +30 |
| thicket, wall, door | — | — |

"—" = impassable, so it never matters in combat.

- **Fliers get no terrain Def/Avoid bonus** (Nick, Q6): they fly above the
  trees. This balances their mobility.

### Building tiles

Four building tiles (Nick, 0301 Q7 and 0037). Costs and bonuses are in
the tables above: Fire Emblem GBA's values, which Nick picked, *tunable*.

| Tile | What it is for | Glyph look | Picture look |
| ---- | -------------- | ---------- | ------------ |
| `fort` | A defensive building for bosses and chokepoints | `╦╦` battlements in `fort` gold (`look-and-feel.md`) | The grey stone tower |
| `house` | A village house to save before raiders burn it (`turn-structure.md`, *Save the village*) | **Lean-to shack** (Nick): a sagging slanted roof, a small window and a door, in `wood` on `wood_bg` | edermunizz's small brown thatched cottage (*Castle and Village*, chosen in 0471, imported by 0460) |
| `gate` | A castle or abbey gate in a wall; often the boss's tile, and a Seize point | **Portcullis** (Nick): a barred grate in an arch, in `fort` gold on `stone_bg` | The dungeon set's archway, "serviceable" (Nick); 0471 may find a better one |
| `throne` | The boss's seat at the end of a hall; the classic Seize point | **Crowned throne** (Nick): a wide back topped with a crown, a cushion, broad legs, in `fort` gold on `floor_bg` | ArMM1998's red-and-gold throne (*Tile Fantasy: Castle*, chosen in 0471, imported by 0460), two tiles tall |

- **One picture per tile in the glyph look** (Nick: two of the same
  letter per tile is "visually confusing"). The house, gate and throne
  are each one 16×16 drawing split over the tile's two cells: our own
  glyphs, added to the font like the gamepad's button shapes
  (`assets-src/fonts/pad-shapes.bdf`). The drawings Nick picked are in
  ticket 0322. They never look like the cursor (`look-and-feel.md`).
- **A house is one tile.** Its tile is where a unit stands to `Evacuate`
  it and what a raider burns (`turn-structure.md`, *Save the village*);
  in that rule, "the house's door" means this tile. Houses appear only on
  maps whose story is about a village (0069).
- **Gate and throne** are where bosses stand and where a `Seize`
  objective points (Chapter 3's scriptorium may be a throne or another
  tile; the chapter ticket picks). Standing on one has no other effect.

### Capturing

**Not in Act 1** (Nick): Act 1 uses only Fire Emblem's **Seize** (a
`Seize((x, y))` objective on a tile, usually a gate or a throne). Capturing may come later, as an option for "a challenging map",
and then **it brings no benefits**: no income, no healing, no supplies.
It only changes who controls the building (Nick: "just another way to
change control"). How it works is open until a map needs it.

### Healing tiles

**Forts, gates and thrones do not heal** (Nick), unlike Fire Emblem GBA.
No tile heals in Act 1: `heal_percent` stays 0 on every terrain.

Nick may want **dedicated healing tiles** later (Nick: "potentially
dedicated heal tiles outside of thrones gates and forts"), a tile whose
only job is to heal. Open until a map needs one.

## Open sub-questions

- **Fliers as late-game classes** (Nick: "tier 3+"): decided in ticket 0017.
  The flying line now starts at tier 3 (`progression.md`).
- **Building tiles, capturing and healing tiles:** decided in ticket 0037
  (above). Still open, for a later map that needs them: how capturing
  works (it gives no benefits), and dedicated healing tiles.
- **Bought pictures for the house and the throne** (and a better gate):
  ticket 0471 chose them with Nick (`look-and-feel.md`, *Art bought
  beside Tiny Tales*); ticket 0460 imported them (2026-11-27).
- Weather (Nick: "no weather for now").
