## Signing secrets for releases

### Release checksums

Keep the primary key offline. CI only gets a signing subkey.

```bash
gpg --batch --passphrase '' --quick-generate-key \
  'Hypokrates Releases <releases@hypokrates.example>' ed25519 cert never
primary=$(gpg --list-keys --with-colons 'Hypokrates Releases' | awk -F: '/^fpr/ {print $10; exit}')
gpg --batch --passphrase '' --quick-add-key "$primary" ed25519 sign 1y
gpg --armor --export "$primary" > docs/release-signing-key.asc

# RELEASE_GPG_KEY_ID: the newest signing subkey
subkey=$(gpg --list-keys --with-colons "$primary" \
  | awk -F: '/^sub/ {s=1; next} s && /^fpr/ {f=$10; s=0} END {print f}')
# RELEASE_GPG_KEY
gpg --armor --export-secret-subkeys "$subkey!"
```

To rotate, add a new subkey, update both secrets and re-export
`docs/release-signing-key.asc`.

```bash
# Verify a download
gpg --import release-signing-key.asc
gpg --verify SHA256SUMS.asc SHA256SUMS
sha256sum --check --ignore-missing SHA256SUMS
```
