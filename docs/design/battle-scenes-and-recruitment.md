# Battle scenes, talking and recruitment

Decided: 2026-09-29
Source: ticket 0705 (review of its starting rules)

## Nick's words

> 1. unit recruitment should not happen during the same battle but be
> recruited for use for after the battle, revise any tickets or notes that
> contradict this
>
> 2. talking should trigger a pre-written script, it does not matter who
> initiates but will trigger the script and whoever is supposed to start
> talking will begin as the first speaker according to script participants
>
> 3. only certain ppl should be recruitable so this reads to me like you
> think everyone is recruitable... lets say 5 brigands are trash and one is a
> leader and somehow you recruit them I guess this can hold... but tbh I
> think most recruitment triggers should be via defeating them or completing
> a quest which happens outside of battle
>
> 4. sure, most SRPG games just have a set number of lines for a boss, like
> first attack/on attacked, halfway mark, and defeated
>
> 7. sure
>
> 8. sure

Then, on the follow-up questions:

> 1A
>
> 2A - but these should not play on every battle or it will be
> repetitive... again they should be triggered once per moment like first
> battle, first time at half hp, or defeat
>
> 3A

(1A: a unit talked into joining leaves the battlefield at once. 2A: a
boss's special line for a character replaces its general line. 3A: an area
scene plays only where a unit ends its move.)

Then, on Claude's starting rules (PR #92):

> 1. talking should not use the turn
> 2. again, it should follow a script not just be a random line
> 3. so far we shouldn't have this talk to recruit option... I thought I
> already saaid this.
> 4. sure

(1: talking is free. 2: when two characters fight, one written scene plays,
not a line from each. 3: no recruiting by talking, for now; this replaces
1A above. 4: the half-HP timing below stands.)

Then, asked again for Act 1 (ticket 0069, 2026-10-22), about the outline
still saying Joss is "talk-recruited":

> I think we can have several methods, like side stories, scripted joins in
> scenes, beating in battle and they join after the fight (this would be
> best in a big battle with a single win condition like a boss and some
> sub-boss that is optional to kill and will join), we can have some that
> join on story beats and some that are totally optional... maybe some even
> for achievements like you killed 5000 units you rewound 100 times etc
> similar to how Dark Souls 2 tracks your deaths and rewards with steel prot
> ring. But talk to join just feels odd to me, at least in-battle.

The story part of this decision is in the private assets repository, `story/design/battle-scenes-and-recruitment.md`.

## Rules

### Recruitment

- **Only characters a map marks as recruitable** can be recruited. Every
  other unit is just an enemy.
- **Nobody changes sides during a battle.** A recruited character leaves the
  battlefield and **joins the army after the battle is won** (0801 adds them
  to the roster when the battle's result is applied). Losing or restarting
  the battle undoes it, like anything else in that battle.
- Ways to recruit (Nick, 0069: "several methods"):
  1. **Defeat them**: a map marks an enemy as "joins you if defeated". When
     it falls it says its line, leaves the map, and joins after the battle.
     Best as an **optional sub-boss** in a big battle whose win condition is
     something else (a boss), so the player chooses to beat them.
  2. **In a scene, on a story beat**: the character joins in a story scene
     before or after a battle, with no battle condition.
     The examples of the first two: the story part of this decision is in the private assets repository, `story/design/battle-scenes-and-recruitment.md`.
  3. **Side stories / quests outside battle**: later, with the world map
     (`world-structure.md`); ticket 1009.
  4. **Achievements** (Nick: "maybe"): a recruit earned for a long-run feat
     ("you killed 5000 units, you rewound 100 times"), like Dark Souls 2's
     rewards for its death count. Not in Act 1; see *Open sub-questions*.
  Some recruits are on the story's path; some are **totally optional** and
  can be missed for good (Nick).
- **No recruiting by talking** (Nick, PR #92, and again in 0069: "talk to
  join just feels odd to me, at least in-battle").

### Talking

- A map lists which two characters can talk. **Either one may start it**
  (the player picks `Talk` with whichever of the two is their unit, next to
  the other). It always plays the same pre-written scene; who speaks first
  is up to the script.
- **Talking doesn't use the unit's turn** (Nick): like changing weapons,
  the unit can still move and act afterwards. It gives no EXP (*Claude's
  starting rule*). The map says whether a talk can happen once or again.
- Talking never recruits (see above).

### Boss lines

- A boss has a set of lines for **moments**, each played **once per
  battle**: the first fight (attacking or attacked), the **first time its HP
  drops to half or less** (the line plays right after that fight; not if the
  fight defeats it), and when it is defeated (before it leaves the map).
- A boss may have **special lines for certain characters** (e.g. Harl and
  the lead). When that character fights it, the special line plays
  **instead of** the general one, and the general line never plays against
  that character (2A). Each line still plays only once.
- **One scene per fight** (Nick: "it should follow a script"): a fight
  never strings together a line from each fighter. If the two fighters
  have a scene written for the two of them (Harl and the lead), that scene
  plays, whoever attacks. Otherwise the one fight line available plays; if
  both fighters had one, the one the map lists first plays now and the
  other waits for that character's next fight.

### Other scene moments

- **Turn start:** a scene can play when a given turn's phase starts, after
  its banner.
- **Map areas:** a scene can play when a unit (a certain character, or any
  unit of a side) **ends its move** in an area; walking through, being
  pushed in or arriving there as a reinforcement doesn't count (3A).
- **Falling:** a unit's fall line plays before it leaves the map; a player
  unit can have a Classic death line and a Casual retreat line
  (`death-and-difficulty.md`).
- **Skipping:** skipping a fight's animation still stops for its lines; the
  scene itself can be skipped with its own skip key.

## What the story remembers

Decided: 2026-12-01
Source: ticket 0780 (asked with an options page and the question pop-up)

### Nick's words

Asked whether a reply picked in a camp talk is remembered by a scene
chapters later (options: no, as in the Fire Emblem GBA games; a line or
two, as in Mass Effect's callbacks; it opens or closes a camp event or a
side quest, as in Triangle Strategy; only a few marked decisions, as in
Tactics Ogre):

> we can keep it rather open ended while the writer is still being worked
> out. So right now im of the opinion yes, it should remember, but the
> impact might be small like just a conditional, or huge like whole quests
> decided by things

Asked whether a battle's outcome is remembered (options: only who lived
and who joined; what the battle already tracks, such as houses saved, an
optional sub-boss beaten, a boss who got away; that plus a choice asked in
the middle of a battle):

> I think C could be cool but for now we can do B since it's a small lift
> to track this

Asked whether the player sees what was remembered (only in later lines; a
note at the moment, as in Telltale's games; a journal page): **A, only in
later lines.**

### Rules

- **A reply is remembered.** Any reply the player picks in a scene (a
  camp event, a support, a story scene) can be
  remembered, and any later scene can read it. How much it changes is
  the script's choice, from small to large (Nick: "open ended while the
  writer is still being worked out"):
  - a line or two of a later scene;
  - whether a camp event appears;
  - whether a side quest opens, or how it goes ("whole quests decided by
    things").
- **A support's reply still never changes its rank or points**
  (`supports.md`). Remembering it doesn't change that: a later scene may
  read it, the support track may not.
- **Battles remember what they already track** (Nick: B). A later scene
  or camp event may read, from a won battle:
  - how many of a village's houses stood (Chapter 2's 3, 4 or 5);
  - whether an optional enemy (a sub-boss, an optional recruit) was
    beaten;
  - whether a boss got away (0069's bosses who retreat).
  Who is alive and who was recruited are read as before (`@if` on who is
  there, ADR-0055). Only a battle that is **won** counts: losing,
  restarting or rewinding undoes anything in that battle, as for
  recruits.
- **No choices asked in the middle of a battle** for now (Nick: "C could
  be cool but for now we can do B"): no prompt in a fight to spare or
  finish a commander, chase or let go. See *Open sub-questions*.
- **The player sees it only in what is said later** (Nick: A). No
  "they will remember that" note, no journal page of choices.
- **Content may be missed for good** because of a remembered reply or
  battle, as side quests already can (`world-structure.md`, *Can be missed
  for good, with a reminder*): once such a side quest has been discovered,
  its reminder shows as for any other. *The agent's reading*: a camp event
  that never appears needs no reminder, as camp events are extras.
- **Not branching routes.** "Whole quests" means side quests and scenes,
  not the main path splitting; routes stay deferred (`world-structure.md`,
  *Not in this system*).
- **Which scenes remember what** is the writer's, once hired (0766):
  nothing here names a scene, and no script line is written for it yet
  (dialogue writing is paused).

## Open sub-questions

- Quest recruitment (outside battle): ticket 1009, with the world map.
- **Choices in the middle of a battle** (0780, Nick: "C could be cool"):
  a prompt in a fight to spare or finish a commander, chase or let go,
  that changes the fight and is remembered. Needs a decision ticket when
  a chapter wants one (how it is shown, and that a rewind can redo it).
- Recruits earned by achievements (Nick, 0069: "maybe"): which feats, and
  which characters. Not needed for Act 1; ask when the later acts' cast is
  written.
