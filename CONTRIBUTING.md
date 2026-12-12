# Contributing: how to make a change and open a pull request

This is the step-by-step workflow for every change, big or small. If you haven't set up your
computer yet, do [docs/INSTALL.md → Part 2](docs/INSTALL.md#part-2-work-on-it-set-up-your-computer-for-development) first.

**The golden rule:** never push directly to the main branch. Every change goes through a
**pull request (PR)**: a page on GitHub where others review your change before it's merged.

```
 pick a task ──▶ make a branch ──▶ change code ──▶ test ──▶ commit ──▶ push ──▶ open PR ──▶ review ──▶ merged 🎉
```

---

## 1. Pick something to work on

* Look at the **Issues** tab on GitHub, or the task list in [docs/INTERN_GUIDE.md](docs/INTERN_GUIDE.md#good-first-tasks).
* Tell the team what you're taking (comment on the issue, or post in the team chat) so two people
  don't do the same thing.
* Keep it **small**. One feature or fix per pull request. Small PRs get reviewed faster.

## 2. Get the latest code and make a branch

A **branch** is your own copy of the code where you can experiment without affecting anyone else.

```bash
git switch main          # go to the main branch
git pull                 # download everyone else's latest changes
git switch -c your-name/short-description
```

Name branches like `asha/zoom-indicator` or `ravi/fix-tab-close-crash`: your name, then a few words.

> Check which branch you're on at any time with `git status`.

## 3. Make your change

* Edit the code. The [code map in the README](README.md#how-the-code-is-organised) tells you which file does what.
* Run the browser to try it: `cargo run`
* Keep the code readable: clear names, and comments that explain **why**, not what.

## 4. Check your work

Run these three commands before every commit. GitHub runs them too, and your PR can't be
merged if they fail:

```bash
cargo fmt                     # auto-formats the code (just run it, no need to read the output)
cargo test                    # runs the unit tests: everything must say "ok"
cargo clippy -- -D warnings   # Rust's linter: fix anything it reports
```

Then click around the browser to make sure you didn't break anything:
open a site, open/close tabs, back/forward, type in the address bar.

## 5. Commit

A **commit** is a saved snapshot of your changes, with a message describing them.

```bash
git status                    # see which files you changed
git add src/toolbar.rs        # stage the files you want to commit (or `git add -A` for all)
git commit -m "Show the zoom level in the toolbar"
```

Good commit messages:

* Start with a verb, describe **what** changed: `Add bookmarks button`, `Fix crash when closing the last tab`
* Keep the first line under ~60 characters.
* ❌ Avoid: `fix`, `changes`, `wip`, `asdf`

It's fine to make several small commits on your branch.

## 6. Push your branch to GitHub

```bash
git push -u origin your-name/short-description
```

The first time, Git may ask you to sign in. Choose **Sign in with your browser**.
After the first push, plain `git push` is enough.

## 7. Open the pull request

1. Go to <https://github.com/skopiaai/Browser>. You'll usually see a yellow banner,
   **"your-name/short-description had recent pushes"**. Click **Compare & pull request**.
   *(No banner? Click the **Pull requests** tab → **New pull request**, set **base: main** and
   **compare: your branch**.)*
2. Check the top line says **base: `main`** ← **compare: `your branch`**.
3. **Title:** one line saying what the PR does, e.g. `Show the zoom level in the toolbar`.
4. **Description:** GitHub pre-fills a template. Fill in every section:
   * **What** you changed and **why**.
   * **How you tested it**, e.g. "Opened 5 tabs, closed them in different orders".
   * **Screenshots**: for anything visual, drag and drop an image into the description box.
     (Windows: `Win+Shift+S`. Mac: `Cmd+Shift+4`.)
   * Link the issue it fixes by writing `Fixes #12` (this closes issue 12 automatically when merged).
5. On the right, under **Reviewers**, add your mentor.
6. Click **Create pull request**. If it isn't ready for review yet, click the arrow next to
   the button and choose **Create draft pull request** instead.

## 8. Wait for the checks

At the bottom of your PR, GitHub builds the browser on Linux, checks the formatting and
runs the tests and the linter (**Checks**). This takes a while: up to an hour the first time.

* ✅ **All green**: great!
* ❌ **Red**: click **Details** next to the failing check, scroll to the first red error,
  fix it on your computer, then commit and `git push` again. The checks re-run automatically.

**Want a Windows or Mac download of your branch?** PR checks don't build those (they use a
lot of Actions minutes). If your change needs testing on the other operating system, ask
your mentor, or start one yourself: **Actions** tab → **Build** → **Run workflow** → pick
your branch. See [Need a fresh build?](docs/INSTALL.md#need-a-fresh-build).

## 9. Respond to review

Your reviewer may leave comments asking for changes. This is normal and how everyone learns,
including senior engineers.

* Make the requested changes on the same branch, commit, and `git push`. The PR updates by itself.
  **Don't open a new PR.**
* Reply to each comment (e.g. "Done" or explain your reasoning), then click **Resolve conversation**.
* If you disagree or don't understand a comment, ask! Discussion is welcome.

## 10. Merge and clean up

When the PR is approved and the checks are green, your mentor (or you, if allowed) clicks
**Squash and merge**. Then tidy up on your computer:

```bash
git switch main
git pull                                       # now includes your merged change 🎉
git branch -d your-name/short-description      # delete your old branch
```

Start your next change from step 2.

---

## Common Git situations

**"I need the latest changes from main in my branch"** (e.g. GitHub says *This branch is out-of-date*):

```bash
git switch main && git pull
git switch your-name/short-description
git merge main
# fix any conflicts (see below), then:
git push
```

**"Merge conflict!"** Git couldn't combine two edits to the same lines. Open the files it lists, and
look for blocks like:

```
<<<<<<< HEAD
your version
=======
the other version
>>>>>>> main
```

Edit the code so it's correct (often keeping parts of both), delete the `<<<<<<<`, `=======` and
`>>>>>>>` lines, then:

```bash
git add <the files you fixed>
git commit
git push
```

VS Code shows conflicts with handy **Accept Current / Accept Incoming / Accept Both** buttons.

**"I committed to main by mistake"** (and haven't pushed):

```bash
git switch -c your-name/rescue-branch    # your commit now lives on a new branch
git switch main
git reset --hard origin/main             # put main back the way it was
git switch your-name/rescue-branch       # carry on here
```

**"I want to throw away my uncommitted changes to a file":** `git restore path/to/file`

**Stuck?** Run `git status`. It usually tells you what to do next. If not, ask. Never use
`git push --force` on a shared branch without checking with your mentor first.

---

## Reviewing other people's PRs

Reviewing is one of the best ways to learn the codebase. When someone asks you to review:

1. Read the description first: what is it trying to do?
2. Click **Files changed**. Click a line number to leave a comment.
3. Try it: check out the branch (or start a Windows/Mac build of it, see section 8):
   `git fetch && git switch their-branch && cargo run`.
4. Be kind and specific: "Could we rename `x` to `tab_count` so it's clearer?" beats "bad name".
5. Click **Review changes** → **Approve**, or **Request changes** with what's needed.
