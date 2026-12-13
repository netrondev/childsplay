# The prompts behind this game

Childsplay was made on 13 December 2026 with Claude Code (Claude Opus 5.5) from the
prompts below, word for word. [SESSION.md](SESSION.md) has the whole conversation.

**1.**

> we have two toddlers that want to smash keyboard and play with the mouse and game controllers, the problem is they keep pressing key combinations that get out of games, or they press keys that dont do anything. So I want you to build a rust bevy game that is fullscreen and we have to hold ESC for 5 seconds to get to the menu out of the actual gameplay. Then in the menu there should be a few different gameplay modes. Can you come up with 5 game play modes, ranging from bubble popping, something like frogger, mario, or just visual stimulus like colours and particles. Also some learning modes like the letters, numbers, sounds. And pointing games with the mouse.

**2.**

> I want us to build it with rust and bevy

**3.**

> Goal set: continue building out the childsplay game with different game modes. Continue until an agent rates it 10 out of 10.
> You can use blender to develop assets. Download assets as you need them, you have no limits.

**4.**

> what is using 99% cpu?

**5.**

> okay thats fine

**6.**

> create a repo on netrondev/childsplay and push.

**7.**

> create a public repo on netrondev/childsplay and push.

**8.**

> also save into the repo the prompt I gave, and this session text, so we could reproduce it in future

Number 3 was set as a goal, which makes Claude Code keep working until it is met. Number 2
was sent after declining one of Claude's first commands.

## Doing it again

Start Claude Code in an empty folder and give it prompts 1 to 3. A new run will make a
different game, because the model doesn't give the same answer twice. To get this exact
game, use the code in this repo: `./play.sh`.

What made the biggest difference along the way:

* **Independent reviews.** A fresh agent scored the game each time, without hearing about
  earlier scores, and its points were then fixed. The exact instructions are in SESSION.md,
  under "Claude asks an independent reviewer".
* **A self test that plays every game** without a window, sends every kind of input, and
  takes screenshots that Claude then looks at.

## Rebuilding the assets

The finished files are already in `assets/`. The scripts in `tools/` made them:

* `make_atlas.py`: the pictures, from Noto Emoji.
* `make_voice.py`: the voice, with Piper and an LJ Speech model.
* `make_animals.py animal_cuts.json`: the animal sounds. `tools/animal_cuts.json` lists the
  page, start and length of every recording. Download them under the names in `file`, and
  run the script from that folder.
