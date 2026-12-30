# The bar at the login screen

Normally fnstrip starts when you log in, and until then the Touch Bar is dark. This shows it at the
login screen too: always locked, with Esc, the brightness and keyboard light buttons, F1 to F12
while Fn is held, the time and the battery.

**Not tried on a real login screen yet.** It was made for GDM (GNOME). Others should work if theirs
is a graphical login session of its own, as logind sees it.

- **When you log in,** it stops, and your own fnstrip takes over. After you log out, it's back.
- **Not earlier in the boot:** T1Bridge only takes a renderer from the user whose graphical session
  is on screen, so there's nothing while the computer starts, or where you type a disk's password.
- **No volume or media buttons:** those need a desktop.

## Install

It needs T1Bridge, systemd and `setpriv` (part of util-linux). It uses a copy of fnstrip of its own,
since the login screen can't read your home folder. From this folder:

```sh
sudo install -Dm755 ~/.local/bin/fnstrip /usr/local/bin/fnstrip
sudo install -Dm755 fnstrip-login-screen /usr/local/bin/fnstrip-login-screen
sudo install -Dm644 config.toml /etc/fnstrip-login-screen/fnstrip/config.toml
sudo install -Dm644 fnstrip-login-screen.service /etc/systemd/system/fnstrip-login-screen.service
sudo systemctl daemon-reload
sudo systemctl enable --now fnstrip-login-screen.service
```

Then save your work and log out to see it.

After updating fnstrip, run the first command again, and
`sudo systemctl restart fnstrip-login-screen.service`.

## How it works, and who can do what

`fnstrip-login-screen` runs as root and waits, asking logind what's on screen. While that's a login
screen, it runs fnstrip as the login screen's user, with the `t1bridge` group and no other rights.
Your own setup isn't touched.

Anyone at the computer can use this bar, so its config keeps it locked and has no buttons that run
commands. Don't add `[[button]]`, `[[extras]]` or rows to it, and leave `locked_status` as it is. If the config is
missing, fnstrip isn't started, as its default buttons would show.

## If something's wrong

`journalctl -b -u fnstrip-login-screen` says what happened.

- **No "login screen (user …)" line:** logind doesn't see a login screen. While it shows, run
  `loginctl list-sessions` over SSH: there should be one with the class `greeter` on `seat0`.
- **"hardware connection was lost" again and again:** T1Bridge refuses the renderer. Once or twice
  as you log in is normal.

## Remove

```sh
sudo systemctl disable --now fnstrip-login-screen.service
sudo rm -r /etc/fnstrip-login-screen
sudo rm /etc/systemd/system/fnstrip-login-screen.service \
  /usr/local/bin/fnstrip-login-screen /usr/local/bin/fnstrip
sudo systemctl daemon-reload
```
