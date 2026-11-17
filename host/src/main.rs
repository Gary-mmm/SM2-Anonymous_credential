//! Deterministic arkworks generator for the phase-1 square relation.
//!
//! The EIP-197 conversion follows zkmcu-host-gen 0.1.0 (MIT OR Apache-2.0),
//! reduced here to the single fixed `x=3, y=9` experiment and augmented with
//! negative vectors and independent zkmcu host cross-checks.

use std::env;
use std::error::Error;
use std::fmt::Write as _;
use std::fs;
use std::path::{Path, PathBuf};

use ark_bn254::{Bn254, Fq, Fr};
use ark_ec::AffineRepr;
use ark_ff::{BigInteger, PrimeField};
use ark_groth16::Groth16;
use ark_relations::r1cs::{
    ConstraintSynthesizer, ConstraintSystemRef, LinearCombination, SynthesisError,
};
use ark_snark::SNARK;
use rand_chacha::rand_core::SeedableRng;
use rand_chacha::ChaCha20Rng;
use sha2::{Digest, Sha256};
use zkmcu_verifier::Error as ZkmcuError;

const SEED: u64 = 0xA11C_E5E7;

#[derive(Clone)]
struct SquareCircuit {
    x: Option<Fr>,
    y: Option<Fr>,
}

impl ConstraintSynthesizer<Fr> for SquareCircuit {
    fn generate_constraints(self, cs: ConstraintSystemRef<Fr>) -> Result<(), SynthesisError> {
        let y = cs.new_input_variable(|| self.y.ok_or(SynthesisError::AssignmentMissing))?;
        let x = cs.new_witness_variable(|| self.x.ok_or(SynthesisError::AssignmentMissing))?;
        cs.enforce_constraint(
            LinearCombination::from(x),
            LinearCombination::from(x),
            LinearCombination::from(y),
        )
    }
}

fn fq_be32(value: Fq) -> [u8; 32] {
    let bytes = value.into_bigint().to_bytes_be();
    let mut out = [0_u8; 32];
    out[32 - bytes.len()..].copy_from_slice(&bytes);
    out
}

fn fr_be32(value: Fr) -> [u8; 32] {
    let bytes = value.into_bigint().to_bytes_be();
    let mut out = [0_u8; 32];
    out[32 - bytes.len()..].copy_from_slice(&bytes);
    out
}

fn g1_eip197(point: &ark_bn254::G1Affine) -> [u8; 64] {
    let mut out = [0_u8; 64];
    if let Some((x, y)) = point.xy() {
        out[..32].copy_from_slice(&fq_be32(x));
        out[32..].copy_from_slice(&fq_be32(y));
    }
    out
}

fn g2_eip197(point: &ark_bn254::G2Affine) -> [u8; 128] {
    let mut out = [0_u8; 128];
    if let Some((x, y)) = point.xy() {
        out[..32].copy_from_slice(&fq_be32(x.c1));
        out[32..64].copy_from_slice(&fq_be32(x.c0));
        out[64..96].copy_from_slice(&fq_be32(y.c1));
        out[96..].copy_from_slice(&fq_be32(y.c0));
    }
    out
}

fn encode_vk(vk: &ark_groth16::VerifyingKey<Bn254>) -> Vec<u8> {
    let mut out = Vec::new();
    out.extend_from_slice(&g1_eip197(&vk.alpha_g1));
    out.extend_from_slice(&g2_eip197(&vk.beta_g2));
    out.extend_from_slice(&g2_eip197(&vk.gamma_g2));
    out.extend_from_slice(&g2_eip197(&vk.delta_g2));
    out.extend_from_slice(&(vk.gamma_abc_g1.len() as u32).to_le_bytes());
    for point in &vk.gamma_abc_g1 {
        out.extend_from_slice(&g1_eip197(point));
    }
    out
}

fn encode_proof(proof: &ark_groth16::Proof<Bn254>) -> Vec<u8> {
    let mut out = Vec::with_capacity(256);
    out.extend_from_slice(&g1_eip197(&proof.a));
    out.extend_from_slice(&g2_eip197(&proof.b));
    out.extend_from_slice(&g1_eip197(&proof.c));
    out
}

fn encode_public(values: &[Fr]) -> Vec<u8> {
    let mut out = Vec::with_capacity(4 + 32 * values.len());
    out.extend_from_slice(&(values.len() as u32).to_le_bytes());
    for value in values {
        out.extend_from_slice(&fr_be32(*value));
    }
    out
}

fn sha256(bytes: &[u8]) -> String {
    let digest = Sha256::digest(bytes);
    let mut text = String::with_capacity(64);
    for byte in digest {
        write!(&mut text, "{byte:02x}").expect("writing to String cannot fail");
    }
    text
}

fn write_vector(dir: &Path, name: &str, bytes: &[u8]) -> Result<(usize, String), Box<dyn Error>> {
    fs::write(dir.join(name), bytes)?;
    Ok((bytes.len(), sha256(bytes)))
}

fn main() -> Result<(), Box<dyn Error>> {
    let out_dir = env::args_os()
        .nth(1)
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("vectors/square"));
    fs::create_dir_all(&out_dir)?;

    let x = Fr::from(3_u64);
    let y = Fr::from(9_u64);
    let wrong_y = Fr::from(10_u64);
    let mut rng = ChaCha20Rng::seed_from_u64(SEED);

    let (pk, vk) =
        Groth16::<Bn254>::circuit_specific_setup(SquareCircuit { x: None, y: None }, &mut rng)?;
    let proof = Groth16::<Bn254>::prove(
        &pk,
        SquareCircuit {
            x: Some(x),
            y: Some(y),
        },
        &mut rng,
    )?;

    let ark_valid = Groth16::<Bn254>::verify(&vk, &[y], &proof)?;
    let ark_wrong_public = Groth16::<Bn254>::verify(&vk, &[wrong_y], &proof)?;
    assert!(ark_valid, "arkworks rejected its valid proof");
    assert!(!ark_wrong_public, "arkworks accepted y=10");

    let vk_bytes = encode_vk(&vk);
    let proof_bytes = encode_proof(&proof);
    let public_9 = encode_public(&[y]);
    let public_10 = encode_public(&[wrong_y]);
    let mut proof_invalid = proof_bytes.clone();
    proof_invalid[..32].fill(0xff);

    let zkmcu_valid_result = zkmcu_verifier::verify_bytes(&vk_bytes, &proof_bytes, &public_9);
    let zkmcu_wrong_public_result =
        zkmcu_verifier::verify_bytes(&vk_bytes, &proof_bytes, &public_10);
    let zkmcu_invalid = zkmcu_verifier::verify_bytes(&vk_bytes, &proof_invalid, &public_9);
    assert_eq!(
        zkmcu_valid_result,
        Ok(true),
        "zkmcu host cross-check rejected valid proof"
    );
    assert_eq!(
        zkmcu_wrong_public_result,
        Ok(false),
        "zkmcu host cross-check accepted y=10"
    );
    assert!(
        matches!(zkmcu_invalid, Err(ZkmcuError::InvalidFq)),
        "expected InvalidFq, got {zkmcu_invalid:?}"
    );
    let zkmcu_valid = true;
    let zkmcu_wrong_public = false;

    let files = [
        ("vk.bin", vk_bytes.as_slice()),
        ("proof.bin", proof_bytes.as_slice()),
        ("public-9.bin", public_9.as_slice()),
        ("public-10.bin", public_10.as_slice()),
        ("proof-invalid.bin", proof_invalid.as_slice()),
    ];

    let mut manifest = String::from(
        "# Phase-1 deterministic vector manifest\nrelation=x*x=y\nx=3\ny=9\nwrong_y=10\n",
    );
    writeln!(&mut manifest, "generator_seed=0x{SEED:08x}")?;
    writeln!(&mut manifest, "arkworks_valid={ark_valid}")?;
    writeln!(&mut manifest, "arkworks_wrong_public={ark_wrong_public}")?;
    writeln!(&mut manifest, "zkmcu_valid={zkmcu_valid}")?;
    writeln!(&mut manifest, "zkmcu_wrong_public={zkmcu_wrong_public}")?;
    writeln!(&mut manifest, "zkmcu_invalid={zkmcu_invalid:?}")?;
    for (name, bytes) in files {
        let (length, hash) = write_vector(&out_dir, name, bytes)?;
        writeln!(&mut manifest, "file={name} bytes={length} sha256={hash}")?;
    }
    fs::write(out_dir.join("manifest.txt"), manifest.as_bytes())?;

    print!("{manifest}");
    println!("output={}", out_dir.display());
    Ok(())
}
