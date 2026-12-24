# Publishing `hyperx-control` to the AUR (`yay`, `paru`, `shelly`)

This package is configured for the GitHub release tarball of `Krekerik/hyperx-linux-control` (`_reponame=hyperx-linux-control`).

Once `v1.0.0` is published on GitHub:

1. Ensure `packaging/arch/PKGBUILD` has the real `sha256sums` (via `updpkgsums`) and `.SRCINFO` is generated:
   ```bash
   cd packaging/arch
   updpkgsums
   makepkg --printsrcinfo > .SRCINFO
   ```
2. Register your SSH public key (`~/.ssh/id_ed25519.pub`) at https://aur.archlinux.org/account/.
3. Push the AUR repository using the `master` branch (AUR requires `master`):
   ```bash
   cd /home/petrt/.gemini/antigravity/scratch/hyperx-control-aur
   git push -u origin master
   ```
4. Users on Arch / CachyOS / Manjaro / EndeavourOS can then install it with:
   ```bash
   yay -S hyperx-control
   # or
   paru -S hyperx-control
   # or search "hyperx-control" in Shelly
   ```
