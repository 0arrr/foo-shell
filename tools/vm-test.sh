#!/usr/bin/env bash
# Prueba el one-liner en una VM con Arch recién instalado (subagente foo-vm-test, fase 4 del plan).
#
#   tools/vm-test.sh <imagen.qcow2> [FOO_REF] [--from-source]
#
# <imagen.qcow2>: la imagen «cloud» oficial de Arch (archlinux-x86_64-cloudimg.qcow2 de
# https://geo.mirror.pkgbuild.com/images/latest/, ~550 MB; bajarla es decisión de la persona). La VM arranca
# sobre una copia (la imagen no se toca), con cloud-init: usuario `foo` con sudo sin contraseña y la
# clave SSH temporal de esta prueba.
#
# Mide cuánto tarda el one-liner, comprueba que NO se instaló `rust` (salvo --from-source), que
# `foo-shell` quedó instalado, que niri valida la config que dejó `fooos setup`, y que una segunda corrida
# no cambia nada. Deja el registro en /tmp/foo-vm-<pid>/.
set -euo pipefail

image="${1:?uso: tools/vm-test.sh <imagen.qcow2> [FOO_REF] [--from-source]}"
ref="${2:-latest}"
mode="${3:-}"
work="/tmp/foo-vm-$$"
mkdir -p "$work"
echo "registro en $work"

qemu-img create -q -f qcow2 -F qcow2 -b "$(realpath "$image")" "$work/disk.qcow2" 20G
ssh-keygen -q -t ed25519 -N "" -f "$work/key"

mkdir -p "$work/seed"
cat > "$work/seed/meta-data" <<EOF
instance-id: foo-vm-test
local-hostname: foo-vm
EOF
cat > "$work/seed/user-data" <<EOF
#cloud-config
users:
  - name: foo
    sudo: ALL=(ALL) NOPASSWD:ALL
    shell: /bin/bash
    ssh_authorized_keys:
      - $(cat "$work/key.pub")
EOF
# La semilla de cloud-init como disco con etiqueta CIDATA (sin herramientas extra: un vfat con mtools
# si está, o xorriso).
if command -v mkfs.vfat >/dev/null && command -v mcopy >/dev/null; then
    truncate -s 2M "$work/seed.img"
    mkfs.vfat -n CIDATA "$work/seed.img" >/dev/null
    mcopy -i "$work/seed.img" "$work/seed/user-data" "$work/seed/meta-data" ::
else
    xorriso -as mkisofs -quiet -o "$work/seed.img" -V CIDATA -J -r "$work/seed"
fi

port=$((20000 + RANDOM % 10000))
qemu-system-x86_64 -enable-kvm -m 4096 -smp 4 -nographic \
    -drive file="$work/disk.qcow2",if=virtio -drive file="$work/seed.img",if=virtio,format=raw \
    -nic user,model=virtio,hostfwd=tcp:127.0.0.1:$port-:22 >"$work/console.log" 2>&1 &
qemu=$!
trap 'kill $qemu 2>/dev/null || true' EXIT

ssh_vm() { ssh -q -i "$work/key" -o StrictHostKeyChecking=no -o UserKnownHostsFile=/dev/null -p "$port" foo@127.0.0.1 "$@"; }
echo "esperando a la VM…"
for _ in $(seq 1 120); do ssh_vm true 2>/dev/null && break; sleep 2; done
ssh_vm true

ssh_vm 'sudo pacman-key --init >/dev/null 2>&1; sudo pacman-key --populate archlinux >/dev/null 2>&1; true'
args="-- --yes"
[ "$mode" = --from-source ] && args="--from-source -- --yes"
start=$(date +%s)
ssh_vm "curl -fsSL https://oarvyn.github.io/foo-shell/install.sh | FOO_REF=$ref sh -s $args" 2>&1 | tee "$work/install.log"
end=$(date +%s)
echo "one-liner: $((end - start)) s" | tee -a "$work/result.txt"

{
    ssh_vm 'pacman -Q foo-shell' && echo "bien: foo-shell instalado" || echo "mal: falta foo-shell"
    if [ "$mode" != --from-source ]; then
        ssh_vm 'pacman -Q rust' >/dev/null 2>&1 && echo "mal: se instaló rust" || echo "bien: sin rust"
    fi
    ssh_vm 'niri validate -c ~/.config/niri/config.kdl' && echo "bien: niri valida la config" || echo "mal: niri rechaza la config"
    ssh_vm 'test -f ~/.config/niri/foo-binds.kdl' && echo "bien: atajos de foo copiados" || echo "mal: faltan los atajos de foo"
    before=$(ssh_vm 'sha256sum ~/.config/niri/config.kdl')
    ssh_vm "curl -fsSL https://oarvyn.github.io/foo-shell/install.sh | FOO_REF=$ref sh -s $args" >"$work/second.log" 2>&1 || true
    after=$(ssh_vm 'sha256sum ~/.config/niri/config.kdl')
    [ "$before" = "$after" ] && echo "bien: la segunda corrida no cambia la config" || echo "mal: la segunda corrida cambió config.kdl"
} | tee -a "$work/result.txt"
