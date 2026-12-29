# Maintainer: Maxim Kuznetsov (TalArc) <maximkuznetsov612@gmail.com>
pkgname=sidebridge
pkgver=0.1.0
pkgrel=1
pkgdesc="SideBridge made by TalArc — cross-platform companion pairing macOS and Arch Linux (Hyprland) over LAN"
arch=('x86_64')
url="https://github.com/ArchBWT/SideBridge"
license=('MIT')
depends=('wayland' 'libxkbcommon' 'fontconfig' 'openssl')
optdepends=(
  'lan-mouse: software KVM daemon'
  'fcitx5: layout switching immune to wlroots virtual keyboard group resets'
  'wireplumber: PipeWire volume and microphone mute control'
  'playerctl: media control from Touch Bar'
  'wl-clipboard: copy fingerprints and MTMR JSON to clipboard'
)
makedepends=('cargo')
source=()
sha256sums=()

build() {
  cd "${startdir}"
  export CARGO_TARGET_DIR="${startdir}/target"
  cargo build --release --locked
}

package() {
  cd "${startdir}"
  install -Dm755 "target/release/sidebridge" "${pkgdir}/usr/bin/sidebridge"
  install -Dm644 "assets/sidebridge.desktop" "${pkgdir}/usr/share/applications/sidebridge.desktop"
  sed -i 's|Exec=/home/smith/.local/bin/sidebridge|Exec=/usr/bin/sidebridge|' \
    "${pkgdir}/usr/share/applications/sidebridge.desktop"
}
