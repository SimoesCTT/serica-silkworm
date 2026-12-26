//! Pro unlock: monthly codes, only SHA-256 hashes ship. No master secret.
pub const PRO_PRICE_USD_MONTH: u32 = 9;
pub const FREE_BATCH_LIMIT: usize = 1;
pub const FREE_HISTORY_DAYS: usize = 7;
pub const SUPPORT_EMAIL: &str = "amexsimoes@gmail.com";
// Stripe/Payhip links wired at release; placeholders replaced by store step.
pub const STRIPE_PRO_URL: &str = "STRIPE_PRO_URL_PLACEHOLDER";
pub const PAYHIP_URL: &str = "PAYHIP_URL_PLACEHOLDER";

const HASHES: &[(&str,&str)] = &[
    ("202601", "1fda5eb1d74a6dac7546070e675053a1f0a0a9985a089158ea7e5baa6fbc5082"),
    ("202602", "cbd5af0ae7675ed968212fe329d10f90bf5d853d81dd032eea8dd704dd0b71b0"),
    ("202603", "0a2abdf8f700b29e1860de54f1597c9b8984c28b31c90dafadb116ba620c634a"),
    ("202604", "97c63e38b096c7a7f132c99ac9c5e9885223f05fc810c6deabea25ed198a46ec"),
    ("202605", "d5e341e14228a315099f7d07c236f8f2b778c61a186b6c17db8141bf680e8fbb"),
    ("202606", "d144ec26d34f2ec56e6a372d1dcbdf2eedd09da793c7b08a110c1e8e6ca2dcec"),
    ("202607", "f787a38618d24db305b97719485ef3de1a8d46075cfedf32507e4571e21eafd5"),
    ("202608", "002bdb8505eb6b67b431032e9d08fc33d9e4004c1fc263ee07f3cbf8389fd8a8"),
    ("202609", "8475f58a7024ac669e6a9291367370961ddb51e172171496840f72217f0e39e5"),
    ("202610", "bf71efa3e6e12291f3754ea30239df3d1773307d235b4dddea95be341bfa3a9d"),
    ("202611", "c071efce4969ef1a729a0e943e20af6fe23f79c5b4be37981e418d93b366501a"),
    ("202612", "3586e51e8b4ce568df71af7c18666dd9b3468f5842ffe00b83b0269f3a0ed8ff"),
    ("202701", "ea02981013d85eaecf7b2061eb56119c77cd548aa08cce71e333fd97bd34fe3f"),
    ("202702", "a173cf6b427d8760036d30af9084fa708cd847d0ee5ccf5de31304d9548655b1"),
    ("202703", "b0bbbe09f60e03fe35f6d8ba8e5e686e9237d6e16f79ba569dc06516548b0997"),
    ("202704", "73edaa66f39d286badc6d759b0819a3c5b1cbaabb1e153a3faaf61128bd9cad4"),
    ("202705", "049bfbe22dc48e9167b146e1064e042f69a17ed7b6c57108e962eecb586a0d89"),
    ("202706", "aab1d78604203f9b3d1c0f1b45c570e97d8aa68754b0331aeff7a733a812fe49"),
    ("202707", "3f1642e251efaa6f46ffa5f145d1def35aa9308c7ddafe62f8371c95eb995ae4"),
    ("202708", "a07136859ebbdc6021ce82bb20948a35f14551dbdeffc8920003a6aa814e80ba"),
    ("202709", "2f06fe4bc44cd6db2e091d914519eab14a297c71aee418f3238b004ed85c68b6"),
    ("202710", "2f8550c6796c68e4cbf13137234ec478dc42a7b7b843f7fb5c6546961f1c69ab"),
    ("202711", "d118a53f2d02b172f70c22d7583f92667ec006d23105ae732deba9808a1b052d"),
    ("202712", "45cc174c0287f6e09f80ae98ebfcaf1b932c0af5919c2c4387d8757989bd2fe1"),
    ("202801", "f8f53acb7f99d86057126a0302ce5173ae306298d263c59189b25c2c2d2dd742"),
    ("202802", "c1fbee9c24d745eaccf5e2b76d9661b9f30dbc7fa74634adc0c50483bebc5c14"),
    ("202803", "b1a31ab32f2374db171ca00d15cb9554bf2bf73c549053c12c64b0a44896ec83"),
    ("202804", "e5d818b01f9e2d3e5af643e550b01f6945065bb174015efb7658c0e69da50ab7"),
    ("202805", "9621fc8e1815ee2b22f9a485ed79d9ef773e7ac45c265d8e3d4741bf2ec58895"),
    ("202806", "dbafca3ffa96b40156cf6b6b1f6da8acb8919db90aeb6dfbfeae614e2cb34352"),
    ("202807", "4669e0cc6dc8ec9182d747d976e37f4582e3687346590786a1a8f4995eb4fbdd"),
    ("202808", "c1a5748177b9ed7efcf785cadf4fd59abbc0954b6bf9dc6e25e7649bef5d08b7"),
    ("202809", "5168518e2bb9fad0cd74a79fb15b4108ff60a7ce2c33cdc55795e69db86b1231"),
    ("202810", "2b40cc95731cb453701104777018d22a9644b086c1b0bf933e7c62c1d38366d4"),
    ("202811", "f98e52c6ba7ca3efc0c72f14646c98d039ce91b7594955818790368d71025fcc"),
    ("202812", "8f5df0e24a5bd7081ddbf746aed84dcf36ad27d6b482ad892489ba930864406f"),
];

pub fn verify_pro(code: &str, today_yyyymm: &str) -> bool {
    let code = code.trim().to_uppercase();
    let digest = sha256_hex(code.as_bytes());
    HASHES.iter().any(|(month,hash)| *month==today_yyyymm && *hash==digest)
}

// Compact SHA-256 (FIPS 180-4), std only.
pub fn sha256_hex(data:&[u8])->String{
    const K:[u32;64]=[0x428a2f98,0x71374491,0xb5c0fbcf,0xe9b5dba5,0x3956c25b,0x59f111f1,0x923f82a4,0xab1c5ed5,0xd807aa98,0x12835b01,0x243185be,0x550c7dc3,0x72be5d74,0x80deb1fe,0x9bdc06a7,0xc19bf174,0xe49b69c1,0xefbe4786,0x0fc19dc6,0x240ca1cc,0x2de92c6f,0x4a7484aa,0x5cb0a9dc,0x76f988da,0x983e5152,0xa831c66d,0xb00327c8,0xbf597fc7,0xc6e00bf3,0xd5a79147,0x06ca6351,0x14292967,0x27b70a85,0x2e1b2138,0x4d2c6dfc,0x53380d13,0x650a7354,0x766a0abb,0x81c2c92e,0x92722c85,0xa2bfe8a1,0xa81a664b,0xc24b8b70,0xc76c51a3,0xd192e819,0xd6990624,0xf40e3585,0x106aa070,0x19a4c116,0x1e376c08,0x2748774c,0x34b0bcb5,0x391c0cb3,0x4ed8aa4a,0x5b9cca4f,0x682e6ff3,0x748f82ee,0x78a5636f,0x84c87814,0x8cc70208,0x90befffa,0xa4506ceb,0xbef9a3f7,0xc67178f2];
    let mut h:[u32;8]=[0x6a09e667,0xbb67ae85,0x3c6ef372,0xa54ff53a,0x510e527f,0x9b05688c,0x1f83d9ab,0x5be0cd19];
    let mut msg=data.to_vec(); let bitlen=(data.len() as u64)*8;
    msg.push(0x80); while msg.len()%64!=56 { msg.push(0); } msg.extend_from_slice(&bitlen.to_be_bytes());
    for chunk in msg.chunks(64){
        let mut w=[0u32;64];
        for i in 0..16 { w[i]=u32::from_be_bytes([chunk[4*i],chunk[4*i+1],chunk[4*i+2],chunk[4*i+3]]); }
        for i in 16..64 { let s0=w[i-15].rotate_right(7)^w[i-15].rotate_right(18)^(w[i-15]>>3);
            let s1=w[i-2].rotate_right(17)^w[i-2].rotate_right(19)^(w[i-2]>>10);
            w[i]=w[i-16].wrapping_add(s0).wrapping_add(w[i-7]).wrapping_add(s1); }
        let (mut a,mut b,mut c,mut d,mut e,mut f,mut g,mut hh)=(h[0],h[1],h[2],h[3],h[4],h[5],h[6],h[7]);
        for i in 0..64 {
            let s1=e.rotate_right(6)^e.rotate_right(11)^e.rotate_right(25);
            let ch=(e&f)^((!e)&g);
            let t1=hh.wrapping_add(s1).wrapping_add(ch).wrapping_add(K[i]).wrapping_add(w[i]);
            let s0=a.rotate_right(2)^a.rotate_right(13)^a.rotate_right(22);
            let maj=(a&b)^(a&c)^(b&c);
            let t2=s0.wrapping_add(maj);
            hh=g; g=f; f=e; e=d.wrapping_add(t1); d=c; c=b; b=a; a=t1.wrapping_add(t2);
        }
        for (i,v) in [a,b,c,d,e,f,g,hh].iter().enumerate(){ h[i]=h[i].wrapping_add(*v); }
    }
    h.iter().map(|x|format!("{:08x}",x)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn sha256_known_vector(){
        assert_eq!(sha256_hex(b"abc"),"ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad");
        assert_eq!(sha256_hex(b""),"e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855");
    }
    #[test] fn rejects_wrong_code(){ assert!(!verify_pro("SERICA-202612-XXXXXX","202612")); }
}
