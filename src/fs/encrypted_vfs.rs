use crate::cap::{CapRights, Capability};
use chacha20poly1305::{aead::AeadInPlace, ChaCha20Poly1305, KeyInit, Nonce, Tag};

pub const SECTOR_SIZE: usize = 512;

#[derive(Clone)]
pub struct AuthenticatedSector {
    pub ciphertext: [u8; SECTOR_SIZE],
    pub tag: [u8; 16],
}

pub struct EncryptedVfs {
    domain_cap: Capability,
    blocks: [Option<AuthenticatedSector>; 64],
}

impl EncryptedVfs {
    pub fn mount(domain_cap: Capability) -> Result<Self, &'static str> {
        if !domain_cap.is_usable(CapRights::ALL) {
            return Err("encrypted VFS requires a fully authorized domain capability");
        }
        Ok(Self {
            domain_cap,
            blocks: [const { None }; 64],
        })
    }

    fn aad(&self, sector: u64) -> [u8; 16] {
        let badge = self.domain_cap.badge;
        let root = self.domain_cap.revoke_root();
        let mut aad = [0u8; 16];
        aad[0..8].copy_from_slice(&badge.to_le_bytes());
        aad[8..16].copy_from_slice(&(root ^ sector).to_le_bytes());
        aad
    }

    fn cipher(&self) -> Result<ChaCha20Poly1305, &'static str> {
        let mut key = [0u8; 32];
        let badge = self.domain_cap.badge.to_le_bytes();
        let root = self.domain_cap.revoke_root().to_le_bytes();
        for i in 0..16 {
            key[i] = badge[i % 8];
            key[i + 16] = root[i % 8];
        }
        ChaCha20Poly1305::new_from_slice(&key).map_err(|_| "invalid domain key")
    }

    fn nonce(&self, sector: u64) -> [u8; 12] {
        let seed = self.domain_cap.badge ^ sector.rotate_left(17) ^ self.domain_cap.revoke_root();
        let mut nonce = [0u8; 12];
        let seed_bytes = seed.to_le_bytes();
        for (index, byte) in nonce.iter_mut().enumerate() {
            *byte = seed_bytes[index % seed_bytes.len()].wrapping_add(index as u8);
        }
        nonce
    }

    pub fn write_sector(
        &mut self,
        sector: u64,
        plaintext: &[u8; SECTOR_SIZE],
    ) -> Result<(), &'static str> {
        if sector as usize >= self.blocks.len() {
            return Err("sector outside sandboxed VFS");
        }
        if self.domain_cap.revoked {
            return Err("domain capability revoked");
        }
        let aad = self.aad(sector);
        let nonce_bytes = self.nonce(sector);
        let nonce = Nonce::from_slice(&nonce_bytes);
        let cipher = self.cipher()?;
        let mut ciphertext = *plaintext;
        let tag = cipher
            .encrypt_in_place_detached(nonce, &aad, &mut ciphertext)
            .map_err(|_| "AEAD encryption failed")?;
        let mut tag_bytes = [0u8; 16];
        tag_bytes.copy_from_slice(tag.as_slice());
        self.blocks[sector as usize] = Some(AuthenticatedSector {
            ciphertext,
            tag: tag_bytes,
        });
        Ok(())
    }

    pub fn read_sector(&mut self, sector: u64) -> Result<[u8; SECTOR_SIZE], &'static str> {
        if sector as usize >= self.blocks.len() {
            return Err("sector outside sandboxed VFS");
        }
        if self.domain_cap.revoked {
            return Err("domain capability revoked");
        }
        let encrypted = self.blocks[sector as usize]
            .as_ref()
            .ok_or("sector not initialized")?
            .clone();
        let aad = self.aad(sector);
        let nonce_bytes = self.nonce(sector);
        let nonce = Nonce::from_slice(&nonce_bytes);
        let cipher = self.cipher()?;
        let mut plaintext = encrypted.ciphertext;
        let tag = Tag::from_slice(&encrypted.tag);
        cipher
            .decrypt_in_place_detached(nonce, &aad, &mut plaintext, tag)
            .map_err(|_| "authenticated tamper detected")?;
        Ok(plaintext)
    }

    pub fn tamper_sector(&mut self, sector: u64) -> Result<(), &'static str> {
        let block = self
            .blocks
            .get_mut(sector as usize)
            .and_then(|b| b.as_mut())
            .ok_or("sector not initialized")?;
        block.ciphertext[0] ^= 0x80;
        Ok(())
    }
}
