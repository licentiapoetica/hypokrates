# Gentoo overlay

```sh
eselect repository add sable git https://git.sable.moe/SableClient/gentoo-sable.git
emaint sync -r sable
emerge --ask net-im/sable-bin
```

In-app updates are disabled; update through Portage.

## Packaging

This directory is an ebuild template from upstream Sable. It still points at their releases.

Run `pkgcheck scan` here to lint it.
