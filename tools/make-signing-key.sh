#!/usr/bin/env bash
# Crea la clave GPG que firma los paquetes de foo (ADR 0003). Se corre UNA vez, a mano, por quien
# mantiene el proyecto: la clave privada es un secreto y solo vive en GitHub Actions.
#
#   tools/make-signing-key.sh <carpeta-segura>
#
# Deja en <carpeta-segura> (fuera del repo) el GNUPGHOME con la clave y `foo-private.asc`; en el repo,
# la clave pública en packaging/keys/foo.asc y la huella en install/get.sh. Después:
#   1. Subí `foo-private.asc` como secreto FOO_GPG_PRIVATE_KEY (y la frase como FOO_GPG_PASSPHRASE).
#   2. Guardá una copia de la carpeta en un lugar seguro y offline; borrala de la máquina.
#   3. Commit de packaging/keys/foo.asc e install/get.sh.
set -euo pipefail

dir="${1:?uso: tools/make-signing-key.sh <carpeta-segura>}"
root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
case "$(cd "$(dirname "$dir")" && pwd)/" in "$root"/*) echo "la carpeta no puede estar dentro del repo"; exit 1 ;; esac
mkdir -p "$dir"
chmod 700 "$dir"
export GNUPGHOME="$dir/gnupg"
mkdir -p "$GNUPGHOME"
chmod 700 "$GNUPGHOME"

read -r -s -p "Frase para la clave (vacía = sin frase): " pass
echo
gpg --batch --pinentry-mode loopback --passphrase "$pass" \
    --quick-generate-key "foo Shell packages <packages@foo.invalid>" ed25519 sign 3y
fpr="$(gpg --with-colons --list-secret-keys | awk -F: '$1=="fpr"{print $10; exit}')"

gpg --batch --pinentry-mode loopback --passphrase "$pass" --armor --export-secret-keys "$fpr" > "$dir/foo-private.asc"
chmod 600 "$dir/foo-private.asc"
mkdir -p "$root/packaging/keys"
gpg --armor --export "$fpr" > "$root/packaging/keys/foo.asc"
sed -i "s/^KEY_FPR=.*/KEY_FPR=\"\${FOO_KEY_FPR_OVERRIDE:-$fpr}\"/" "$root/install/get.sh"

echo "huella: $fpr"
echo "privada: $dir/foo-private.asc  → secreto FOO_GPG_PRIVATE_KEY"
echo "pública: packaging/keys/foo.asc; install/get.sh ya tiene la huella"
