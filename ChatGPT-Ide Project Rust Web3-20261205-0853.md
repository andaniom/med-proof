# Ide Project Rust Web3

**User:** Anonymous  
**Created:** 12/5/2026 8:40:56  
**Updated:** 12/5/2026 8:53:22  
**Exported:** 12/5/2026 8:53:53  
**Link:** [https://chatgpt.com/c/6b136ba7-a334-83ec-9ada-dd3b03ef6c1e](https://chatgpt.com/c/6b136ba7-a334-83ec-9ada-dd3b03ef6c1e)  

## Response:
12/5/2026, 8:49:47 AM · gpt-6

Berikut PRD **MedProof v0.1 - Draft** berdasarkan keputusan yang sudah ditetapkan: target seluruh ekosistem healthcare, model open-core, MVP berbentuk platform, dan Solana sebagai blockchain awal.

Saya mengambil pendekatan bahwa MedProof bukan sekadar aplikasi untuk mengecek tanda tangan PDF, melainkan **infrastruktur kepercayaan digital untuk dokumen dan data kesehatan**\. Platform harus dapat digunakan oleh institusi yang memakai BSrE, PSrE lain, maupun institusi yang belum menggunakan penyedia tanda tangan elektronik tersertifikasi.

**MEDPROOF** (Draft v0.1)

# Universal Digital Document Trust Infrastructure

One platform. Multiple signature providers. Verifiable documents.

---

Product model

**Open-core**

Initial blockchain

**Solana**

Target market

**Healthcare ecosystem**

MVP direction

**Integrated platform**

**document: **

# MEDPROOF
## Product Requirements Document (PRD)

**Version:** 0.1  
**Status:** Draft  
**Product:** MedProof  
**Category:** Healthcare Infrastructure / Digital Trust / Web3  
**Product Model:** Open-core  
**Initial Blockchain:** Solana  
**Document Owner:** Product & Engineering  
**Last Updated:** December 2026

---

# 1. Executive Summary

## 1.1 Product Overview

MedProof adalah platform infrastruktur digital trust yang dirancang untuk membantu institusi kesehatan menerbitkan, mengelola, membagikan, dan memverifikasi dokumen kesehatan secara aman, transparan, dan dapat diverifikasi secara independen.

MedProof memungkinkan rumah sakit, klinik, laboratorium, fasilitas kesehatan, dan penyedia software kesehatan untuk menghasilkan dokumen digital yang memiliki bukti integritas, identitas penerbit, provenance, dan status verifikasi.

Platform mendukung berbagai mekanisme tanda tangan elektronik, termasuk:

- BSrE.
- Penyedia Sertifikasi Elektronik (PSrE) lainnya.
- Institutional Digital Signature.
- MedProof Native Cryptographic Signature.

MedProof menggunakan Rust sebagai backend utama, PostgreSQL untuk penyimpanan data, MinIO untuk penyimpanan dokumen, dan Solana untuk pencatatan bukti integritas dokumen.

Informasi medis dan identitas pasien tidak disimpan secara langsung di blockchain.

## 1.2 Vision

Menjadi universal trust infrastructure yang memungkinkan dokumen kesehatan diverifikasi lintas institusi, sistem informasi, dan penyedia tanda tangan elektronik.

## 1.3 Mission

1. Menyediakan mekanisme verifikasi dokumen kesehatan yang independen.
2. Menghubungkan berbagai signature provider dalam satu platform.
3. Memungkinkan institusi kesehatan membangun kepercayaan digital tanpa harus bergantung pada satu vendor.
4. Menyediakan mekanisme document provenance dan tamper-evident audit.
5. Mendorong interoperabilitas dokumen kesehatan melalui standar terbuka.

## 1.4 Product Positioning

**MedProof is not a replacement for electronic signature certification providers.**

MedProof merupakan lapisan interoperabilitas dan verifikasi yang berada di atas berbagai mekanisme tanda tangan elektronik dan sistem penerbitan dokumen.

MedProof melengkapi sistem yang sudah ada, bukan menggantikannya.

---

# 2. Problem Statement

## 2.1 Current Problems

Dokumen kesehatan digunakan dalam berbagai aktivitas, seperti:

- Pemeriksaan kesehatan.
- Pemeriksaan laboratorium.
- Rawat inap dan rawat jalan.
- Rujukan pasien.
- Klaim asuransi.
- Administrasi rumah sakit.
- Medical check-up.
- Pendidikan dan pekerjaan.
- Pertukaran informasi antar fasilitas kesehatan.

Namun, terdapat beberapa permasalahan.

### Problem A - Document Integrity

Dokumen PDF dapat dimodifikasi setelah diterbitkan. Penerima dokumen tidak selalu memiliki cara independen untuk memastikan bahwa dokumen tersebut masih sama dengan versi yang diterbitkan.

### Problem B - Signature Provider Fragmentation

Setiap institusi dapat menggunakan penyedia tanda tangan elektronik yang berbeda.

Sistem verifikasi menjadi terfragmentasi dan bergantung pada kemampuan masing-masing provider.

### Problem C - Institutions Without Certified Electronic Signatures

Tidak semua rumah sakit, klinik, laboratorium, atau fasilitas kesehatan telah menggunakan BSrE maupun PSrE.

Institusi tersebut tetap membutuhkan mekanisme untuk mengidentifikasi penerbit dan membuktikan integritas dokumen.

### Problem D - Document Provenance

Penerima dokumen tidak selalu dapat mengetahui:

- Siapa penerbit dokumen.
- Institusi mana yang menerbitkannya.
- Kapan dokumen diterbitkan.
- Apakah dokumen pernah diperbarui.
- Apakah dokumen telah dicabut.
- Apakah dokumen berasal dari sumber yang dipercaya.

### Problem E - Cross-Institution Verification

Dokumen yang diterbitkan satu institusi perlu dapat diverifikasi oleh institusi lain tanpa harus mengakses sistem internal penerbit.

## 2.2 Proposed Solution

MedProof menyediakan satu platform dengan empat fondasi utama:

1. Multi-provider signature verification.
2. Digital document integrity.
3. Document provenance and lifecycle management.
4. Blockchain-based tamper-evident proof.

---

# 3. Product Goals and Non-Goals

## 3.1 Product Goals

- Menyediakan platform penerbitan dan verifikasi dokumen digital.
- Mendukung berbagai signature provider melalui adapter architecture.
- Memungkinkan institusi menerbitkan dokumen dengan institutional signing key.
- Mendukung verifikasi dokumen secara publik dengan kontrol privasi.
- Menyediakan patient document vault dan secure sharing.
- Menyediakan issuer registry dan trust management.
- Menyediakan document lifecycle, termasuk revocation dan supersession.
- Menggunakan Solana sebagai initial proof anchoring network.
- Menyediakan API dan SDK untuk integrasi dengan SIMRS, LIS, HIS, dan aplikasi kesehatan lainnya.
- Memungkinkan deployment SaaS maupun self-hosted untuk komponen open-core.

## 3.2 Non-Goals

MedProof tidak bertujuan untuk:

- Menggantikan SIMRS atau EMR.
- Menggantikan sistem rekam medis elektronik.
- Menyimpan seluruh data medis pasien di blockchain.
- Menggantikan kewenangan PSrE.
- Mengklaim institutional signature sebagai certified electronic signature.
- Menentukan kebenaran klinis dari isi dokumen.
- Menggantikan BPOM Track and Trace.
- Menjadi sistem penyimpanan rekam medis lengkap pada MVP.

---

# 4. Target Market and Users

MedProof dirancang untuk seluruh ekosistem healthcare.

## 4.1 Target Customer

| Segment | Use Case |
|---|---|
| Rumah sakit | Penerbitan dan verifikasi resume medis, hasil pemeriksaan, surat keterangan |
| Klinik | Surat keterangan medis dan dokumen pemeriksaan |
| Laboratorium | Hasil laboratorium dan medical check-up |
| Radiologi | Laporan hasil radiologi |
| Fasilitas kesehatan | Surat rujukan dan dokumen pelayanan |
| Pasien | Menyimpan dan membagikan dokumen kesehatan |
| Asuransi | Memverifikasi dokumen yang disampaikan |
| Perusahaan | Memverifikasi dokumen kesehatan karyawan |
| Developer | Mengintegrasikan verifikasi ke aplikasi healthcare |
| Government / Healthcare Institution | Verifikasi dokumen lintas institusi |

## 4.2 User Personas

### A. Platform Super Admin

Mengelola keseluruhan platform MedProof.

Responsibilities:
- Tenant management.
- Subscription management.
- Platform configuration.
- System monitoring.
- Trust policy configuration.

### B. Institution Administrator

Administrator rumah sakit, klinik, atau laboratorium.

Responsibilities:
- Mengelola institusi.
- Mengelola pengguna.
- Mengelola signing provider.
- Mengelola issuer identity.
- Mengatur kebijakan dokumen.

### C. Medical Staff / Document Issuer

Dokter, petugas laboratorium, atau staf yang berwenang menerbitkan dokumen.

Responsibilities:
- Membuat atau mengunggah dokumen.
- Memilih signature provider.
- Menerbitkan dokumen.
- Mengelola status dokumen sesuai kewenangan.

### D. Patient

Pengguna yang memiliki dokumen kesehatan.

Responsibilities:
- Mengakses dokumen.
- Menyimpan dokumen.
- Membagikan dokumen.
- Mengelola akses dokumen.

### E. External Verifier

Pihak yang menerima dokumen dari institusi atau pasien.

Responsibilities:
- Memverifikasi dokumen.
- Memeriksa identitas penerbit.
- Memeriksa integritas dokumen.
- Memeriksa status dokumen.

### F. Developer / Integration Partner

Pengembang sistem eksternal.

Responsibilities:
- Mengintegrasikan API.
- Menggunakan SDK.
- Mengelola API credentials.
- Mengimplementasikan verification workflow.

---

# 5. Product Architecture and Modules

MedProof terdiri dari beberapa domain utama.

## 5.1 Platform Architecture

### A. Identity and Tenant Management

Mengelola identitas platform dan organisasi.

Features:
- User management.
- Authentication.
- Role-based access control.
- Multi-tenant management.
- Organization profile.
- Membership management.
- API credential management.

### B. Issuer Registry

Mengelola identitas institusi yang memiliki kewenangan menerbitkan dokumen.

Features:
- Institution registration.
- Issuer verification.
- Issuer identifier.
- Issuer public key registry.
- Certificate registry.
- Issuer status.
- Key rotation.
- Issuer trust status.

Issuer dapat berupa rumah sakit, klinik, laboratorium, maupun organisasi kesehatan lainnya.

### C. Document Management

Mengelola siklus hidup dokumen.

Features:
- Document upload.
- Document metadata.
- Document classification.
- Document versioning.
- Document issuance.
- Document replacement.
- Document revocation.
- Document status management.
- QR verification generation.

Supported document types:

- Laboratory Report.
- Medical Certificate.
- Discharge Summary.
- Radiology Report.
- Referral Letter.
- Vaccination Certificate.
- Medical Check-up Report.
- Other Healthcare Documents.

### D. Signature Provider Engine

Merupakan salah satu differentiator utama MedProof.

Menyediakan abstraction layer untuk berbagai mekanisme tanda tangan elektronik.

Supported provider categories:

1. BSrE Provider Adapter.
2. External PSrE Adapter.
3. Institutional Signing Adapter.
4. MedProof Native Signing Adapter.

Features:
- Provider registration.
- Provider configuration.
- Provider health status.
- Signature verification.
- Certificate chain validation.
- Certificate expiration checking.
- Signing key management.
- Provider-specific policy.
- Verification result normalization.

Tidak semua provider harus menyediakan kemampuan signing melalui API. Adapter harus mendukung verification-only mode apabila diperlukan.

### E. Verification Engine

Mesin verifikasi independen yang menggabungkan berbagai hasil pemeriksaan.

Verification dimensions:

- File integrity.
- Digital signature validity.
- Certificate validity.
- Issuer identity.
- Issuer trust status.
- Document lifecycle status.
- Blockchain proof.
- Timestamp evidence.

Output verification:

- VERIFIED.
- VERIFIED_WITH_WARNINGS.
- INVALID.
- REVOKED.
- EXPIRED.
- UNKNOWN_ISSUER.
- UNSUPPORTED_SIGNATURE.

Status akhir tidak boleh hanya bergantung pada blockchain.

### F. Patient Vault

Ruang penyimpanan dokumen milik pasien.

Features:
- Document library.
- Document categorization.
- Document preview.
- Document download.
- Secure sharing.
- Expiring access links.
- Sharing revocation.
- Access history.

Patient Vault tidak dimaksudkan menggantikan EMR institusi.

### G. Consent and Sharing Management

Mengelola persetujuan dan pembagian akses dokumen.

Features:
- Create sharing request.
- Share document with verifier.
- Expiration configuration.
- Access scope.
- Revoke access.
- Access audit trail.

Akses ke dokumen harus dapat dibatasi berdasarkan identitas, waktu, dan tujuan penggunaan.

### H. Blockchain Proof Engine

Mengelola pembuatan dan verifikasi bukti integritas pada Solana.

Features:
- Document commitment generation.
- Merkle tree batching.
- Blockchain transaction submission.
- Transaction status tracking.
- Proof retrieval.
- Proof verification.
- Anchor retry mechanism.

Blockchain digunakan untuk bukti integritas dan urutan anchoring, bukan penyimpanan data medis.

### I. API and Developer Platform

Menyediakan integrasi untuk sistem eksternal.

Features:
- REST API.
- API key management.
- OAuth2 / service authentication.
- Webhook.
- SDK.
- API documentation.
- Sandbox environment.
- Usage monitoring.

---

# 6. Core User Journeys

## 6.1 Institution Onboarding

1. Institusi melakukan registrasi.
2. Platform melakukan verifikasi identitas institusi.
3. Institusi memperoleh tenant.
4. Administrator membuat akun pengguna.
5. Administrator mendaftarkan issuer identity.
6. Administrator memilih signature provider.
7. Institusi melakukan konfigurasi provider.
8. Sistem melakukan verification test.
9. Institusi dapat mulai menerbitkan dokumen.

## 6.2 Document Issuance

1. Medical staff membuat atau mengunggah dokumen PDF.
2. Sistem melakukan validasi format dan ukuran.
3. Sistem membuat document identifier.
4. Sistem menghitung SHA-256 dari dokumen final.
5. Sistem membuat document commitment.
6. Sistem meminta proses signing sesuai provider.
7. Signature provider menghasilkan atau memvalidasi signature evidence.
8. Sistem menyimpan dokumen dan metadata.
9. Sistem membuat blockchain proof.
10. Sistem menghasilkan QR verification link.
11. Dokumen berstatus issued.

Catatan: dokumen final yang diverifikasi harus identik dengan dokumen yang ditandatangani dan di-anchor. Apabila dokumen diubah setelah signing, proses penerbitan harus diulang.

## 6.3 Document Verification

1. Verifier membuka verification portal.
2. Verifier mengunggah dokumen atau memindai QR.
3. Sistem menghitung hash dokumen.
4. Sistem mencari metadata dan proof.
5. Sistem memeriksa signature.
6. Sistem memeriksa issuer identity.
7. Sistem memeriksa certificate dan trust policy.
8. Sistem memeriksa document lifecycle.
9. Sistem memverifikasi blockchain proof.
10. Sistem menampilkan hasil verifikasi.

Verification result harus menjelaskan komponen yang berhasil dan gagal, bukan hanya menampilkan satu status hijau.

## 6.4 Patient Sharing

1. Pasien membuka Patient Vault.
2. Pasien memilih dokumen.
3. Pasien membuat sharing link.
4. Pasien mengatur masa berlaku dan akses.
5. Sistem menghasilkan secure token.
6. Verifier mengakses dokumen sesuai izin.
7. Aktivitas akses dicatat.
8. Pasien dapat mencabut akses.

## 6.5 Document Revocation

1. Authorized issuer memilih dokumen.
2. Issuer memberikan alasan pencabutan.
3. Sistem mengubah lifecycle status.
4. Sistem mencatat revocation event.
5. Sistem melakukan anchoring terhadap event jika diperlukan.
6. Verifier yang memeriksa dokumen akan menerima status REVOKED.

Revocation tidak menghapus bukti historis dokumen yang sudah diterbitkan.

---

# 7. Signature and Trust Model

## 7.1 Provider Classification

| Provider | Signature Source | Trust Model |
|---|---|---|
| BSrE | Certified provider | Certificate and applicable trust policy |
| Other PSrE | Certified provider | Provider-specific validation |
| Institutional | Organization-controlled key | Registered issuer identity and key |
| MedProof Native | MedProof-managed or institution-controlled key | Platform-defined cryptographic trust |

## 7.2 Important Legal Distinction

MedProof harus membedakan:

**Certified Electronic Signature**

Tanda tangan elektronik yang menggunakan penyelenggara sertifikasi elektronik sesuai ketentuan yang berlaku.

**Institutional Digital Signature**

Tanda tangan kriptografis yang dikelola institusi menggunakan private key yang terdaftar.

**MedProof Native Cryptographic Signature**

Mekanisme penandatanganan internal untuk membuktikan integritas dan kontrol atas key.

Institutional dan Native Signature tidak otomatis memiliki status hukum yang sama dengan certified electronic signature.

MedProof tidak boleh menampilkan status "Certified" hanya karena signature berhasil diverifikasi secara matematis.

## 7.3 Signature Adapter Architecture

Setiap provider diimplementasikan melalui adapter.

Logical interface:

- sign(document_hash, signing_context)
- verify(document, signature_evidence)
- get_provider_info()
- get_capabilities()
- get_trust_status()

Implementasi harus mendukung provider yang hanya menyediakan verification capability.

---

# 8. Blockchain Strategy

## 8.1 Initial Network

Solana.

Alasan:
- Mendukung transaksi on-chain.
- Memiliki biaya transaksi yang relatif efisien.
- Cocok untuk proof anchoring.
- Memiliki ekosistem developer Rust.

## 8.2 Blockchain Responsibilities

Blockchain bertanggung jawab untuk:

- Menyimpan commitment atau Merkle root.
- Menyediakan bukti bahwa commitment sudah di-anchor.
- Memungkinkan verifikasi proof secara independen.
- Menyediakan referensi transaksi dan slot.

Blockchain tidak bertanggung jawab untuk:

- Menyimpan dokumen medis.
- Menyimpan identitas pasien.
- Menyimpan diagnosis.
- Menentukan kebenaran isi dokumen.
- Mengelola hak akses dokumen.

## 8.3 Privacy Strategy

Jangan menempatkan raw patient data, medical record number, nama pasien, diagnosis, atau metadata medis pada blockchain.

Raw SHA-256 hash juga dapat menimbulkan risiko korelasi terhadap dokumen yang diketahui pihak lain.

MVP sebaiknya menggunakan random document identifier dan commitment yang diberi nonce atau mekanisme salt yang sesuai, kemudian menggunakan Merkle batching untuk mengurangi jumlah transaksi.

Desain commitment harus mempertimbangkan kemampuan verifikasi tanpa mengekspos data pasien.

## 8.4 Blockchain Proof Lifecycle

1. Generate document commitment.
2. Add commitment to batch.
3. Generate Merkle root.
4. Submit root to Solana.
5. Store transaction signature and slot.
6. Generate inclusion proof.
7. Verify proof during document verification.

## 8.5 Chain Abstraction

Walaupun Solana menjadi jaringan awal, business logic tidak boleh bergantung langsung pada Solana.

Gunakan abstraction layer:

- BlockchainProvider.
- AnchorService.
- ProofGenerator.
- ProofVerifier.

Dengan demikian, jaringan lain dapat ditambahkan pada versi berikutnya.

---

# 9. Functional Requirements

Prioritas:
- P0: Wajib tersedia untuk MVP.
- P1: Penting, dapat menyusul setelah MVP.
- P2: Future enhancement.

| ID | Requirement | Priority |
|---|---|---|
| FR-001 | User authentication | P0 |
| FR-002 | Multi-tenant management | P0 |
| FR-003 | Institution registration | P0 |
| FR-004 | Issuer registry | P0 |
| FR-005 | User and role management | P0 |
| FR-006 | Document upload and storage | P0 |
| FR-007 | Document hashing | P0 |
| FR-008 | Institutional signing | P0 |
| FR-009 | Signature provider abstraction | P0 |
| FR-010 | Signature verification | P0 |
| FR-011 | Document verification portal | P0 |
| FR-012 | QR verification | P0 |
| FR-013 | Solana proof anchoring | P0 |
| FR-014 | Merkle proof verification | P0 |
| FR-015 | Document lifecycle management | P0 |
| FR-016 | Revocation management | P0 |
| FR-017 | Verification audit logs | P0 |
| FR-018 | Patient document vault | P0 |
| FR-019 | Secure document sharing | P0 |
| FR-020 | Consent management | P0 |
| FR-021 | API credential management | P0 |
| FR-022 | REST API | P0 |
| FR-023 | Webhook | P1 |
| FR-024 | BSrE integration | P1 |
| FR-025 | External PSrE integration | P1 |
| FR-026 | FHIR integration | P1 |
| FR-027 | Developer SDK | P1 |
| FR-028 | Advanced analytics | P1 |
| FR-029 | Multi-chain support | P2 |
| FR-030 | Verifiable Credentials | P2 |

P0 menandakan kapabilitas platform yang harus memiliki implementasi minimum, bukan berarti setiap provider eksternal sudah terintegrasi pada hari pertama. Integrasi provider yang memerlukan akses API atau kerja sama eksternal memiliki dependency tersendiri.

---

# 10. Non-Functional Requirements

## 10.1 Security

- TLS for all external communication.
- Encryption at rest.
- Secure key management.
- RBAC.
- Tenant isolation.
- API authentication.
- Rate limiting.
- Audit logging.
- Secure file upload validation.
- Malware scanning integration.
- Secrets management.
- Key rotation.
- Backup and recovery.

Private key tidak boleh disimpan dalam plaintext di database.

## 10.2 Privacy

- Minimize patient data collection.
- Do not store medical data on-chain.
- Consent-based sharing.
- Access expiration.
- Revocation of sharing permissions.
- Data retention policy.
- Secure deletion policy where legally applicable.
- Avoid exposing patient identity through public verification URLs.

## 10.3 Performance

Initial engineering targets (subject to benchmark):

- Verification API p95 under 2 seconds excluding external provider and blockchain network delays.
- Document metadata API p95 under 500 ms.
- Asynchronous blockchain anchoring.
- Support concurrent verification requests.
- Large document uploads through streaming or multipart upload.

## 10.4 Availability

Initial target:

- 99.5% monthly availability for managed SaaS.
- Retry and recovery for failed blockchain anchoring.
- Graceful degradation when Solana is unavailable.
- Verification of existing proofs should not require blockchain submission availability.

## 10.5 Scalability

- Stateless application services where practical.
- Horizontal scaling.
- Asynchronous processing.
- Queue-based workloads.
- Object storage for document binaries.
- Database indexing and tenant-aware query design.

---

# 11. System Architecture

## 11.1 Proposed Technology Stack

### Backend

- Rust.
- Axum.
- Tokio.
- SQLx.
- Serde.
- Tracing.
- OpenAPI.

### Frontend

- Next.js.
- TypeScript.
- Tailwind CSS.
- shadcn/ui.
- TanStack Query.
- Recharts.

### Storage

- PostgreSQL.
- MinIO / S3-compatible storage.
- Redis for caching and ephemeral workloads where needed.

### Cryptography

- SHA-256.
- Ed25519.
- X.509 certificate validation.
- CMS / PKCS#7 signature support where applicable.
- PAdES verification support.
- Merkle tree proofs.

### Blockchain

- Solana.
- Rust Solana client libraries.
- Anchor framework if an on-chain program is required.

### Interoperability

- HL7 FHIR.
- DocumentReference.
- Provenance.
- W3C Verifiable Credentials as a future extension.

## 11.2 Logical Architecture

```text
                   MEDPROOF PLATFORM
                           |
             +-------------+-------------+
             |                           |
       Next.js Web UI               External Clients
             |                           |
             +-------------+-------------+
                           |
                     Rust API Layer
                       (Axum)
                           |
       +-------------------+-------------------+
       |                   |                   |
  Identity & Tenant   Document Engine    Verification Engine
       |                   |                   |
       +-------------------+-------------------+
                           |
               +-----------+-----------+
               |                       |
        Signature Engine          Trust Registry
               |                       |
       +-------+--------+              |
       |       |        |              |
      BSrE    PSrE   Institutional     |
                       /Native          |
               +-------+---------------+
                       |
               Blockchain Proof Engine
                       |
                    Solana
                       |
              +--------+--------+
              |                 |
          PostgreSQL           MinIO
```

## 11.3 Suggested Repository Structure

```text
medproof/
├── apps/
│   ├── api/
│   ├── worker/
│   └── web/
│
├── crates/
│   ├── medproof-core/
│   ├── medproof-identity/
│   ├── medproof-document/
│   ├── medproof-crypto/
│   ├── medproof-signature/
│   ├── medproof-verification/
│   ├── medproof-trust/
│   ├── medproof-blockchain/
│   ├── medproof-storage/
│   ├── medproof-consent/
│   └── medproof-audit/
│
├── integrations/
│   ├── bsre/
│   ├── external-psre/
│   ├── fhir/
│   └── solana/
│
├── sdk/
│   ├── rust/
│   └── typescript/
│
├── infrastructure/
│   ├── docker/
│   ├── kubernetes/
│   └── monitoring/
│
└── docs/
    ├── architecture/
    ├── api/
    └── security/
```

---

# 12. Data Model

Core entities:

| Entity | Description |
|---|---|
| Tenant | Organization account |
| User | Platform user |
| Membership | User-to-tenant relationship |
| Institution | Healthcare organization |
| Issuer | Registered document issuer |
| IssuerKey | Public key and key lifecycle |
| SignatureProvider | Registered provider |
| Document | Document metadata |
| DocumentVersion | Immutable document version |
| DocumentSignature | Signature evidence |
| DocumentCommitment | Cryptographic commitment |
| BlockchainAnchor | Solana transaction reference |
| MerkleProof | Inclusion proof |
| DocumentStatusEvent | Document lifecycle event |
| Consent | Sharing permission |
| ShareToken | Temporary document access |
| VerificationRequest | Verification activity |
| AuditEvent | Security and business audit |

## 12.1 Document Lifecycle

```text
DRAFT
  |
  v
PENDING_SIGNATURE
  |
  v
SIGNED
  |
  v
PENDING_ANCHOR
  |
  v
ISSUED
  |
  +------> REVOKED
  |
  +------> SUPERSEDED
```

A document may be verifiable before blockchain anchoring completes, but the result must clearly indicate that blockchain proof is pending.

Document versions must be immutable after issuance. Corrections should create a new version and reference the previous version.

---

# 13. User Interface Requirements

## 13.1 Platform Admin Dashboard

Overview:
- Total tenants.
- Active institutions.
- Total documents.
- Total verifications.
- Blockchain anchoring status.
- Provider integration status.
- Platform usage.

## 13.2 Institution Dashboard

Overview:
- Documents issued.
- Documents verified.
- Pending signatures.
- Pending blockchain anchors.
- Revoked documents.
- Recent activities.

## 13.3 Document Issuance

Features:
- Upload document.
- Document type selection.
- Issuer selection.
- Signature provider selection.
- Document metadata.
- Signing status.
- Anchor status.
- QR generation.

## 13.4 Verification Portal

The verification page must show:

- Document integrity.
- Signature validity.
- Issuer identity.
- Certificate status.
- Trust policy result.
- Blockchain proof.
- Document lifecycle status.
- Verification timestamp.

Example result:

```text
DOCUMENT VERIFICATION

Document Integrity       VALID
Digital Signature        VALID
Issuer Identity          VERIFIED
Certificate              VALID
Blockchain Proof         CONFIRMED
Document Status          ISSUED

Overall Result:
VERIFIED
```

If one component cannot be checked, show UNKNOWN or NOT_CHECKED instead of incorrectly showing VALID.

## 13.5 Patient Vault

Features:
- Document library.
- Search and filter.
- Document preview.
- Document details.
- Share document.
- Manage access.
- Access history.

## 13.6 Trust Provider Management

Features:
- Provider list.
- Provider type.
- Provider status.
- Certificate information.
- Key information.
- Provider capabilities.
- Last verification.
- Configuration.
- Test connection.

---

# 14. API Requirements

Initial API groups:

```text
/api/v1/auth
/api/v1/tenants
/api/v1/institutions
/api/v1/issuers
/api/v1/providers
/api/v1/documents
/api/v1/signatures
/api/v1/verifications
/api/v1/anchors
/api/v1/consents
/api/v1/shares
/api/v1/patients
/api/v1/audit
/api/v1/developer
```

Example endpoints:

```http
POST   /api/v1/institutions
POST   /api/v1/issuers
POST   /api/v1/providers
POST   /api/v1/documents
GET    /api/v1/documents/{id}
POST   /api/v1/documents/{id}/issue
POST   /api/v1/documents/{id}/revoke

POST   /api/v1/verifications
GET    /api/v1/verifications/{id}

POST   /api/v1/consents
POST   /api/v1/shares
DELETE /api/v1/shares/{id}

GET    /api/v1/anchors/{id}
```

Public verification endpoints must return only the minimum information required to establish document trust.

All write operations should support idempotency where appropriate.

---

# 15. Open-Core Business Model

## 15.1 Open-Core Strategy

MedProof will use an open-core model.

Core infrastructure is open-source to encourage adoption, transparency, community contribution, and integration.

Managed and enterprise capabilities provide the commercial opportunity.

### Open Source Core

- Cryptographic document hashing.
- Signature verification framework.
- Provider adapter interface.
- Document verification engine.
- Merkle proof generation and verification.
- Solana proof anchoring integration.
- Basic issuer registry.
- REST API core.
- Self-hosted deployment.

### Commercial / Managed Features

- Managed multi-tenant SaaS.
- Enterprise organization management.
- Advanced RBAC.
- Enterprise audit and compliance reports.
- Managed blockchain anchoring.
- Provider integration services.
- Enterprise support.
- Advanced analytics.
- High-availability deployment.
- Enterprise key management integrations.

The exact open-source license and commercial feature boundary must be finalized before public release.

## 15.2 Revenue Model

- SaaS subscription.
- Enterprise licensing.
- Self-hosted support.
- API usage-based pricing.
- Managed infrastructure.
- Integration and implementation services.

No speculative token or cryptocurrency model is required.

---

# 16. MVP Scope and Roadmap

Although the MVP is a platform, development must be incremental. All major product domains should have a minimum viable foundation, not necessarily a fully mature implementation.

## Phase 1 - Platform Foundation

- Multi-tenant architecture.
- Authentication and authorization.
- Institution management.
- Issuer registry.
- PostgreSQL and MinIO.
- Audit foundation.
- Basic dashboard.

## Phase 2 - Document Trust Core

- Document upload.
- Document metadata.
- SHA-256 hashing.
- Document versioning.
- Institutional signing.
- Signature verification.
- Verification portal.
- QR verification.
- Document revocation.

## Phase 3 - Blockchain Proof

- Solana integration.
- Commitment generation.
- Merkle batching.
- Anchor submission.
- Proof retrieval.
- Proof verification.
- Asynchronous worker.
- Retry and failure handling.

## Phase 4 - Multi-Provider Integration

- Signature provider abstraction.
- BSrE adapter.
- External PSrE adapter framework.
- Certificate validation.
- Provider management dashboard.
- Provider-specific verification policies.

Actual integration with external providers depends on documentation, API availability, credentials, access permission, and cooperation.

## Phase 5 - Patient and Developer Platform

- Patient Vault.
- Secure document sharing.
- Consent management.
- REST API.
- Webhook.
- Developer portal.
- SDK.
- FHIR interoperability foundation.

## Phase 6 - Enterprise and Ecosystem

- Self-hosted enterprise distribution.
- Advanced key management.
- Advanced analytics.
- Multi-chain abstraction.
- Verifiable Credentials.
- Additional healthcare integrations.

---

# 17. Acceptance Criteria

## 17.1 Document Issuance

- Institution can register an issuer.
- Authorized user can upload a PDF.
- System generates a cryptographic hash.
- System can sign using an institutional key.
- System stores signature evidence.
- System generates a verification identifier and QR.
- Issued document cannot be silently modified.

## 17.2 Document Verification

- Original document returns valid integrity result.
- Modified document returns invalid integrity result.
- Unknown issuer is clearly identified.
- Invalid signature is rejected.
- Revoked document returns REVOKED.
- Missing blockchain proof is reported accurately.
- Verification result contains component-level explanations.

## 17.3 Blockchain

- Commitment can be submitted to Solana.
- Anchor transaction reference is stored.
- Merkle inclusion proof can be generated.
- Proof can be independently verified.
- Solana downtime does not prevent access to existing document metadata.
- Failed anchor jobs can be retried safely.

## 17.4 Multi-Tenancy

- Tenant data is isolated.
- Users cannot access another tenant's private documents.
- Tenant roles and permissions are enforced.
- Cross-tenant verification exposes only explicitly public information.

## 17.5 Patient Sharing

- Patient can create a secure sharing link.
- Link expiration is enforced.
- Access can be revoked.
- Access events are audited.
- Unauthorized users cannot access private document content.

---

# 18. Success Metrics

Initial product metrics:

| Metric | Measurement |
|---|---|
| Document issuance | Number of issued documents |
| Verification volume | Number of successful verification requests |
| Verification success | Percentage of valid documents correctly verified |
| Tamper detection | Percentage of modified documents correctly rejected |
| Issuer adoption | Number of active registered institutions |
| Provider coverage | Number of supported signature provider types |
| API adoption | Active integrations |
| Anchor reliability | Successful blockchain anchor rate |
| Verification latency | p50 and p95 response time |
| Platform adoption | Monthly active institutions |

Business targets will be established after pilot deployments and baseline measurements.

---

# 19. Security, Privacy and Compliance

MedProof processes sensitive healthcare-related information. Security and privacy are foundational product requirements.

## 19.1 Security Principles

- Zero trust between tenants.
- Least privilege access.
- Encryption in transit and at rest.
- Strong authentication.
- Secure signing key management.
- Immutable audit history.
- Controlled document access.
- Explicit authorization for sharing.

## 19.2 Key Management

Private keys must not be stored in plaintext.

Preferred options:
- HSM.
- Cloud KMS.
- External signing service.
- Hardware-backed key management.
- Secure institutional key infrastructure.

Key rotation must preserve the ability to verify historical signatures.

## 19.3 Regulatory Considerations

The product must be designed with consideration for applicable Indonesian regulations, including:

- Personal Data Protection Law (UU PDP).
- Electronic Information and Transactions regulations.
- Electronic system operation requirements.
- Healthcare and medical record regulations.
- Electronic signature and PSrE regulations.

Specific legal requirements, retention periods, hosting obligations, and the legal status of each signature model must be reviewed before production deployment.

MedProof must not imply that cryptographic verification alone establishes legal validity or clinical accuracy.

---

# 20. Risks and Dependencies

| Risk | Impact | Mitigation |
|---|---|---|
| PSrE API restrictions | Integration delays | Adapter architecture and provider-specific agreements |
| Private key compromise | Forged documents | HSM/KMS and key rotation |
| Blockchain downtime | Delayed proof | Async queue and retry |
| Patient data exposure | Privacy breach | Data minimization and encryption |
| Hash correlation | Document linkage | Salted commitments and privacy-aware proof design |
| Incorrect issuer registration | Trust failure | Issuer verification and governance |
| Incorrect document source | False confidence | Clear provenance limitations |
| Regulatory uncertainty | Legal risk | Legal review and clear signature classification |
| Excessive MVP scope | Delayed launch | Incremental rollout and feature gates |

---

# 21. Product Differentiation

MedProof differentiates itself through:

1. Multi-provider signature verification.
2. Institutional signing for organizations without PSrE integration.
3. Blockchain-based document integrity evidence.
4. Independent document verification.
5. Document lifecycle and provenance.
6. Healthcare-oriented interoperability.
7. Open-core architecture.
8. SaaS and self-hosted deployment options.

The main competitive advantage is not simply blockchain. It is the combination of provider interoperability, document trust, lifecycle management, and healthcare integration.

---

# 22. Open Questions and Product Decisions

The following items remain unresolved and should be addressed before production implementation:

1. Which document formats must be supported at launch beyond PDF?
2. Which BSrE verification methods and APIs are available for integration?
3. Which external PSrE providers will be prioritized?
4. Will patient accounts be managed directly by MedProof or federated with healthcare institutions?
5. What is the preferred identity verification model for patients?
6. Which Solana network will be used during development and production?
7. Will MedProof operate its own on-chain program or use a simpler transaction-based commitment strategy?
8. What is the final open-source license?
9. What are the exact retention and deletion policies for patient documents?
10. Which legal and compliance requirements apply to each deployment model?

---

# 23. Final Product Definition

**MedProof is an open-core digital trust infrastructure for healthcare documents.**

It enables healthcare institutions, patients, developers, and external verifiers to establish document integrity, issuer provenance, signature validity, and document lifecycle status through a unified platform.

MedProof supports multiple signature providers, institutional cryptographic signing, secure document sharing, and blockchain-based proof anchoring.

Its purpose is to make healthcare documents independently verifiable across organizational and technical boundaries.

**Product tagline:**

One platform. Multiple signature providers. Verifiable documents.

## 5\. Rekomendasi UI/UX platform

Untuk implementasi frontend, saya menyarankan dashboard dipisahkan berdasarkan konteks pengguna, bukan membuat satu dashboard yang sama untuk semua role.

[![SaaS Dashboard UI Design | Modern Analytics Admin Panel by Omnix Studio on Dribbble](https://images.openai.com/static-rsc-4/KuhUanlYdPs32cSFMU07JoSRZHePSHIEmdVfZCTBw4K9xeFdUUUCnaIjr-5F2slGAOqgppOGgCU9cUJrVqWwGzciKlwFHu9vS8ODGFbEZpHg2SwtZ2I8UUfzfnUlu11jud1taQwrVyzzgLa7VSllBymxWNovVH9FNFyA-8MQb7oXaASiBUlzzWRMzPx6fs9x?purpose=fullsize)](https://dribbble.com/shots/27317056-SaaS-Dashboard-UI-Design-Modern-Analytics-Admin-Panel)

**1\. Platform Console**

Super Admin, tenant management, subscription, monitoring, dan platform analytics.

---

[![Hospital Management System Dashboard by Nazar Becks on Dribbble](https://images.openai.com/static-rsc-4/E_R3hbd4-IEVviV3WykkfXYEZnHj_gk8AhM6FcUu7_QBZ9VtL82zWUMF3DkzulURoyh-J7BIIkXVJ1eC2ot-hKUJXC1Hyfar962ivSaKYJydonSDUgVw4VLZ4kYs4WZodXfWEittofRYFF1HfghirCdKMlNh_YwdtUAIVfY5zca68JJaaDKnSAzcCNv4mEIC?purpose=fullsize)](https://dribbble.com/shots/25980437-Hospital-Management-System-Dashboard)

**2\. Institution Console**

Document issuance, issuer registry, provider management, dan audit.

---

[![Provider solutions | Hello Health Agents](https://images.openai.com/static-rsc-4/Mm6UozPy8D9M1zCZ5rsZgB4vPoCLc_qZvBHrzIaupcA8RUJw1_8Il0UAb4TY4nlKIyZ-AD2RbqKPeGAFQSxJLKJGdWxetS7Aps-jDP7TipLjNIOh809zRmStm0eBFB78tOHnH4Oe3hN5sRQL915ZSbgg8gyFjsNO-AqPDzgz5JDaMvYBRaQZij8wNGCpRBpq?purpose=fullsize)](https://ai.hellohealthgroup.com/healthcare-providers)

**3\. Patient Vault**

Dokumen kesehatan, sharing, consent, dan akses dokumen.

---

[![Digital Document Verification | Thirdfort | Thirdfort](https://images.openai.com/static-rsc-4/RBuyrUNhvnfmjumzikpDQz75HdWxsTiwHw5tFUZD0I9PMiGP2RlsC2-Pis2qLX4R4jiLTFaormqRIyNc7o1_-8356TZTc3LhrkXTWoAP5cqY50LG6TUcH2LtAz7MelThd4I8Sh393oXoDyDD1UUl42hsePwncOHCffB6KH8oI46uREsNIX6fdqTuEke0RJKd?purpose=fullsize)](https://www.thirdfort.com/product/document-verification/)

**4\. Public Verification Portal**

Verifikasi dokumen tanpa harus memiliki akun MedProof.

---

[![Image](https://images.openai.com/static-rsc-4/r8wqQivN4c0YI6lstlYUA8Igqanjd3MD-ceVdMX3FlURJMB91f830BPse7mnpaJTC0m-CaNLOisDnNyORyU6MQW2shgGkT5tvvovb-KDIonwIy75jplaQ7OKYwLvFLkryl5BJQL0AHFd52vLKQz3CRD50juf8Ag3N3sR18saRepUfX8g20BC-gq6YO5Lh-vO?purpose=fullsize)](https://www.getapp.co.uk/software/2080732/apideck)

**5\. Developer Portal**

API keys, SDK, webhook, documentation, dan sandbox.

## 6\. Keputusan arsitektur yang menurut saya paling penting

Ada tiga hal yang perlu dijaga sejak awal implementasi\:

1. **Jangan mengikat MedProof pada Solana.** Buat `BlockchainProvider` abstraction. Solana menjadi implementasi pertama, bukan dependency seluruh domain.
2. **Pisahkan signature validity dan document trust.** Dokumen bisa memiliki signature valid tetapi issuer tidak dipercaya, atau blockchain proof valid tetapi dokumennya sudah dicabut.
3. **Jangan menjadikan blockchain sebagai database dokumen.** Gunakan PostgreSQL dan MinIO untuk data off-chain, sedangkan Solana hanya menyimpan commitment.

Satu catatan penting: karena MVP yang dipilih adalah platform penuh, saya menyarankan seluruh domain memiliki fondasi arsitektur sejak awal, tetapi integrasi provider eksternal dan fitur enterprise diluncurkan bertahap. Ini akan menghindari scope MVP yang terlalu besar.

**Langkah berikutnya yang paling tepat adalah menurunkan PRD ini menjadi System Design Document (SDD), ERD PostgreSQL, API contract, dan implementation backlog per fase**, sehingga bisa langsung menjadi dasar repository Rust + Next.js.

## Response:
12/5/2026, 8:52:10 AM · gpt-6

Saya akan menyusunnya sebagai **MedProof Technical Blueprint v0.1**, yang menjadi dokumen pendamping PRD dan *starting point* untuk Codex.

Dokumen ini sengaja dibuat sebagai baseline arsitektur, bukan spesifikasi yang mengunci seluruh implementasi. Codex nantinya boleh mengevaluasi, mengubah, dan memperbaiki desain berdasarkan kebutuhan teknis, hasil eksplorasi repository, library Rust yang tersedia, serta hasil pengujian.

**MEDPROOF** (Technical Blueprint v0.1)

# System Design &amp; Engineering Specification

4 deliverables dalam satu dokumen teknis

**System Design**

Architecture, components, flows

**ERD**

Entities, relations, data ownership

**API Contract**

REST endpoints, payloads, responses

**Implementation Backlog**

Phases, dependencies, acceptance criteria

Dokumen ini menjadi acuan awal Codex, bukan batasan mutlak implementasi.

# 1\. System Design Document

**document: **

# MEDPROOF - SYSTEM DESIGN DOCUMENT

**Version:** 0.1  
**Status:** Draft / Engineering Baseline  
**Product:** MedProof  
**Architecture:** Modular Monolith + Asynchronous Workers  
**Backend:** Rust  
**Frontend:** Next.js  
**Database:** PostgreSQL  
**Object Storage:** MinIO / S3  
**Blockchain:** Solana  
**Product Model:** Open-core, Multi-tenant SaaS

---

## 1. Architecture Principles

MedProof menggunakan prinsip berikut:

1. Modular Monolith First - domain dipisahkan berdasarkan tanggung jawab, tetapi belum harus menjadi microservices.
2. API First - seluruh kemampuan utama dapat diakses melalui API.
3. Security by Design - tenant isolation, encryption, key management, dan audit merupakan bagian dari desain awal.
4. Provider Agnostic - signature dan blockchain tidak boleh mengikat business logic ke vendor tertentu.
5. Privacy by Design - informasi medis tidak ditempatkan di blockchain.
6. Async Processing - pekerjaan signing eksternal, blockchain anchoring, dan document processing dapat berjalan secara asynchronous.
7. Open-core - komponen inti harus dapat dijalankan secara self-hosted.

## 2. High-Level Architecture

```mermaid
flowchart TB
    U[Institution / Patient / Verifier / Developer]

    U --> WEB[Next.js Web Application]
    U --> API_CLIENT[External API Clients]

    WEB --> API[Rust API Gateway - Axum]
    API_CLIENT --> API

    API --> AUTH[Identity & Tenant]
    API --> DOC[Document Engine]
    API --> VERIFY[Verification Engine]
    API --> SIGN[Signature Engine]
    API --> CONSENT[Consent Engine]
    API --> TRUST[Trust Registry]

    DOC --> DB[(PostgreSQL)]
    DOC --> OBJ[(MinIO / S3)]

    SIGN --> PROVIDER[Signature Provider Adapters]
    PROVIDER --> BSRE[BSrE]
    PROVIDER --> PSRE[Other PSrE]
    PROVIDER --> INST[Institutional Signing]
    PROVIDER --> NATIVE[MedProof Native]

    DOC --> QUEUE[Async Job Queue]
    SIGN --> QUEUE
    QUEUE --> WORKER[Rust Worker]

    WORKER --> BLOCKCHAIN[Blockchain Provider]
    BLOCKCHAIN --> SOLANA[Solana Network]

    VERIFY --> DB
    VERIFY --> OBJ
    VERIFY --> BLOCKCHAIN
```

## 3. Application Architecture

### 3.1 Backend

Use Rust with Axum and Tokio.

The initial implementation should be a modular monolith with a separate worker process.

Responsibilities:

- HTTP API.
- Domain orchestration.
- Authentication and authorization.
- Document processing.
- Signature provider orchestration.
- Blockchain anchoring.
- Verification.
- Audit.

### 3.2 Frontend

Next.js with TypeScript.

Application areas:

- Platform Console.
- Institution Console.
- Patient Vault.
- Public Verification Portal.
- Developer Portal.

These may initially share one frontend repository with role-based route groups.

### 3.3 Worker

A separate Rust worker handles asynchronous tasks.

Initial job types:

- DOCUMENT_HASH.
- DOCUMENT_SIGN.
- DOCUMENT_VERIFY.
- BLOCKCHAIN_ANCHOR.
- BLOCKCHAIN_VERIFY.
- DOCUMENT_REVOCATION.
- NOTIFICATION.
- WEBHOOK_DELIVERY.

The job processor must support retries, idempotency, failure handling, and dead-letter processing.

## 4. Proposed Repository Structure

```text
medproof/
├── apps/
│   ├── api/
│   ├── worker/
│   └── web/
│
├── crates/
│   ├── core/
│   ├── config/
│   ├── identity/
│   ├── tenant/
│   ├── issuer/
│   ├── document/
│   ├── signature/
│   ├── verification/
│   ├── trust/
│   ├── blockchain/
│   ├── consent/
│   ├── storage/
│   ├── audit/
│   └── jobs/
│
├── integrations/
│   ├── signature/
│   │   ├── institutional/
│   │   ├── native/
│   │   ├── bsre/
│   │   └── external-psre/
│   │
│   └── blockchain/
│       └── solana/
│
├── migrations/
├── docs/
│   ├── architecture/
│   ├── api/
│   ├── security/
│   └── adr/
│
├── infrastructure/
│   ├── docker/
│   ├── kubernetes/
│   └── monitoring/
│
└── sdk/
    ├── rust/
    └── typescript/
```

Codex may revise the structure after inspecting the chosen libraries and repository constraints.

## 5. Domain Modules

### 5.1 Identity Module

Responsibilities:

- User authentication.
- Session management.
- RBAC.
- Organization membership.
- API credentials.
- Service-to-service authentication.

### 5.2 Tenant Module

Responsibilities:

- Tenant provisioning.
- Tenant configuration.
- Tenant status.
- Subscription plan.
- Tenant isolation.

### 5.3 Issuer Module

Responsibilities:

- Institution identity.
- Issuer registration.
- Issuer verification.
- Public key registration.
- Issuer status.
- Key rotation.

### 5.4 Document Module

Responsibilities:

- Document upload.
- Metadata management.
- Object storage.
- Hash calculation.
- Version management.
- Issuance.
- Revocation.
- Supersession.

### 5.5 Signature Module

Responsibilities:

- Provider registration.
- Provider selection.
- Signature orchestration.
- Signature evidence storage.
- Certificate validation.
- Provider capability discovery.

### 5.6 Verification Module

Responsibilities:

- Document integrity validation.
- Signature validation.
- Issuer trust evaluation.
- Blockchain proof validation.
- Lifecycle validation.
- Normalized verification results.

### 5.7 Blockchain Module

Responsibilities:

- Commitment creation.
- Merkle batching.
- Solana submission.
- Transaction monitoring.
- Inclusion proof generation.
- Proof verification.

### 5.8 Consent Module

Responsibilities:

- Sharing permissions.
- Access tokens.
- Expiration.
- Revocation.
- Access auditing.

### 5.9 Audit Module

Responsibilities:

- Security audit.
- Business event logging.
- Document lifecycle history.
- Provider operation history.
- Administrative activity history.

## 6. Signature Provider Abstraction

Use provider-specific adapters.

Conceptual Rust interface:

```rust
#[async_trait::async_trait]
pub trait SignatureProvider: Send + Sync {
    async fn capabilities(&self)
        -> Result<ProviderCapabilities>;

    async fn sign(
        &self,
        request: SignRequest,
    ) -> Result<SignatureEvidence>;

    async fn verify(
        &self,
        request: VerifyRequest,
    ) -> Result<SignatureVerification>;
}
```

This is a conceptual interface, not a final compilation-ready contract.

The implementation must account for providers that support verification but do not expose remote signing APIs.

Provider capabilities should describe:

- Can sign.
- Can verify.
- Supports PDF.
- Supports detached signatures.
- Supports X.509 certificates.
- Supports timestamp validation.
- Supports revocation checking.
- Supports long-term validation.

Do not treat a successful cryptographic signature check as equivalent to a legally recognized certified electronic signature.

## 7. Blockchain Provider Abstraction

```rust
#[async_trait::async_trait]
pub trait BlockchainProvider: Send + Sync {
    async fn anchor(
        &self,
        commitment: Commitment,
    ) -> Result<AnchorReference>;

    async fn verify(
        &self,
        proof: BlockchainProof,
    ) -> Result<ProofVerification>;

    async fn get_status(
        &self,
        reference: AnchorReference,
    ) -> Result<AnchorStatus>;
}
```

Initial implementation: Solana.

The domain layer must not directly depend on Solana-specific transaction types.

## 8. Document Issuance Flow

```mermaid
sequenceDiagram
    actor User
    participant API
    participant Document
    participant Storage
    participant Signature
    participant Queue
    participant Blockchain

    User->>API: Upload document
    API->>Document: Validate and create draft
    Document->>Storage: Store original document
    Document->>Document: Calculate SHA-256
    Document->>Signature: Request signature
    Signature-->>Document: Signature evidence
    Document->>Document: Finalize immutable version
    Document->>Queue: Create anchor job
    Document-->>API: Issued / Anchor Pending
    API-->>User: Document ID + QR

    Queue->>Blockchain: Submit commitment
    Blockchain-->>Queue: Transaction reference
    Queue->>Document: Update anchor status
```

The signing implementation must define precisely whether signing occurs over the PDF itself or an external document commitment. For PAdES, PDF signing changes the PDF bytes; hash and proof generation must therefore happen against the final signed artifact.

## 9. Verification Flow

```mermaid
sequenceDiagram
    actor Verifier
    participant API
    participant Verification
    participant Storage
    participant Signature
    participant Trust
    participant Blockchain

    Verifier->>API: Upload PDF / QR
    API->>Verification: Start verification
    Verification->>Storage: Retrieve metadata
    Verification->>Verification: Calculate hash
    Verification->>Signature: Verify signature
    Verification->>Trust: Check issuer and certificate
    Verification->>Blockchain: Verify proof
    Verification->>Verification: Evaluate lifecycle
    Verification-->>API: Normalized result
    API-->>Verifier: Verification report
```

## 10. Asynchronous Processing

Use a persistent job mechanism.

Recommended initial options:

- PostgreSQL-backed job queue for a simpler first deployment.
- Redis-backed queue if operationally justified.
- Kafka only if event volume and integration needs justify it.

Do not introduce Kafka merely because the product uses blockchain.

Each job requires:

- Job ID.
- Job type.
- Tenant ID.
- Aggregate ID.
- Idempotency key.
- Attempt count.
- Scheduled retry time.
- Status.
- Error information.
- Created and updated timestamps.

## 11. Security Architecture

### Key management

Private keys must never be stored in plaintext database columns.

Preferred options:

- HSM.
- KMS.
- External PSrE signing service.
- Institution-controlled secure key storage.

### Tenant isolation

- Tenant ID must be enforced at repository/service boundaries.
- PostgreSQL Row-Level Security may be used as defense in depth.
- Public verification must use a dedicated limited-access workflow.
- Never trust a tenant ID supplied by the client without authorization checks.

### File security

- File size limits.
- MIME validation.
- PDF parser validation.
- Malware scanning.
- Content encryption.
- Private object storage.
- Signed download URLs with short expiry.

### Privacy

- No patient PII on-chain.
- Avoid publishing stable raw document hashes.
- Use opaque document identifiers.
- Use randomized commitments or salted commitment construction.
- Restrict public verification output.

## 12. Observability

Use:

- tracing.
- OpenTelemetry.
- Prometheus.
- Grafana.
- Structured JSON logs.

Important metrics:

- API request latency.
- Document issuance latency.
- Verification latency.
- Signature provider latency.
- Blockchain anchor success rate.
- Job retry count.
- Queue backlog.
- Storage errors.
- Tenant usage.

## 13. Architecture Decision Records

Initial ADRs to maintain:

- ADR-001: Modular Monolith First.
- ADR-002: Solana as Initial Blockchain.
- ADR-003: Provider-Agnostic Signature Engine.
- ADR-004: Off-chain Medical Data.
- ADR-005: PostgreSQL and MinIO.
- ADR-006: Asynchronous Anchoring.
- ADR-007: Multi-Tenant Data Isolation.
- ADR-008: Immutable Document Versions.

Every material architecture change should be recorded as a new ADR.

# 2\. Entity Relationship Diagram

Berikut baseline ERD. Saya sengaja memisahkan `document`, `document_version`, `document_signature`, dan `blockchain_anchor` karena keempatnya memiliki lifecycle yang berbeda.

**ERD - Core Data Model**

Logical relationship overview

[![J2TEAM Launch](https://images.openai.com/static-rsc-4/Y_M6jZKqWsZcrgxQZlOaaXu00k3-QEl058ZWPS_VYB62ujANa90MUU-zs-1AP8QEBd5ApKv8AeZW_gKNjWr4hA5nP8Ry_YpXpwVOyZ5kxJuKzIu-zjXRCA5vfXONmhjx6G3hzIg4l_a2MmrGnWOmsRgeP_JHyA4VSbp7r4ehQrpvvOcGOKvZ07rdEcnMPEN7?purpose=fullsize)](https://launch.j2team.dev/products/schemity-the-erd-tool-built-for-software-engineers)

Diagram visual referensi saja. Relasi definitif terdapat pada Mermaid ERD dan SQL baseline di bawah.

```mermaid

erDiagram
    TENANTS ||--o{ USERS : contains
    TENANTS ||--o{ MEMBERSHIPS : has
    USERS ||--o{ MEMBERSHIPS : joins
    TENANTS ||--o{ INSTITUTIONS : owns

    INSTITUTIONS ||--o{ ISSUERS : registers
    ISSUERS ||--o{ ISSUER_KEYS : owns
    TENANTS ||--o{ SIGNATURE_PROVIDERS : configures

    TENANTS ||--o{ DOCUMENTS : owns
    ISSUERS ||--o{ DOCUMENTS : issues
    DOCUMENTS ||--o{ DOCUMENT_VERSIONS : contains

    DOCUMENT_VERSIONS ||--o{ DOCUMENT_SIGNATURES : has
    DOCUMENT_VERSIONS ||--o{ DOCUMENT_COMMITMENTS : creates
    DOCUMENT_COMMITMENTS ||--o{ MERKLE_LEAVES : included_in
    MERKLE_BATCHES ||--o{ MERKLE_LEAVES : contains
    MERKLE_BATCHES ||--o{ BLOCKCHAIN_ANCHORS : anchored_by

    DOCUMENTS ||--o{ DOCUMENT_STATUS_EVENTS : tracks
    DOCUMENTS ||--o{ CONSENTS : shared_under
    USERS ||--o{ CONSENTS : grants
    CONSENTS ||--o{ SHARE_TOKENS : creates
    DOCUMENTS ||--o{ VERIFICATION_REQUESTS : verified_by

    TENANTS ||--o{ AUDIT_EVENTS : records
    TENANTS ||--o{ JOBS : schedules

    TENANTS {
        uuid id PK
        varchar name
        varchar slug
        varchar status
        timestamptz created_at
    }

    USERS {
        uuid id PK
        varchar email
        varchar password_hash
        varchar status
        timestamptz created_at
    }

    MEMBERSHIPS {
        uuid id PK
        uuid tenant_id FK
        uuid user_id FK
        varchar role
    }

    INSTITUTIONS {
        uuid id PK
        uuid tenant_id FK
        varchar name
        varchar institution_type
        varchar registration_number
        varchar status
    }

    ISSUERS {
        uuid id PK
        uuid institution_id FK
        varchar issuer_code
        varchar display_name
        varchar status
    }

    ISSUER_KEYS {
        uuid id PK
        uuid issuer_id FK
        varchar key_id
        varchar algorithm
        text public_key
        varchar status
        timestamptz valid_from
        timestamptz valid_until
    }

    SIGNATURE_PROVIDERS {
        uuid id PK
        uuid tenant_id FK
        varchar provider_type
        varchar provider_name
        jsonb capabilities
        varchar status
    }

    DOCUMENTS {
        uuid id PK
        uuid tenant_id FK
        uuid issuer_id FK
        varchar document_code
        varchar document_type
        varchar lifecycle_status
        timestamptz created_at
    }

    DOCUMENT_VERSIONS {
        uuid id PK
        uuid document_id FK
        int version_number
        varchar storage_key
        varchar sha256
        varchar mime_type
        bigint file_size
        timestamptz issued_at
    }

    DOCUMENT_SIGNATURES {
        uuid id PK
        uuid document_version_id FK
        uuid provider_id FK
        varchar signature_type
        jsonb evidence
        varchar verification_status
    }

    DOCUMENT_COMMITMENTS {
        uuid id PK
        uuid document_version_id FK
        varchar commitment_algorithm
        varchar commitment_value
        varchar nonce_reference
    }

    MERKLE_BATCHES {
        uuid id PK
        varchar merkle_root
        varchar status
        timestamptz created_at
    }

    MERKLE_LEAVES {
        uuid id PK
        uuid batch_id FK
        uuid commitment_id FK
        int leaf_index
        jsonb inclusion_proof
    }

    BLOCKCHAIN_ANCHORS {
        uuid id PK
        uuid batch_id FK
        varchar network
        varchar transaction_signature
        varchar status
        bigint slot_number
    }

    DOCUMENT_STATUS_EVENTS {
        uuid id PK
        uuid document_id FK
        varchar previous_status
        varchar new_status
        text reason
        timestamptz created_at
    }

    CONSENTS {
        uuid id PK
        uuid document_id FK
        uuid granted_by_user_id FK
        varchar purpose
        timestamptz expires_at
        varchar status
    }

    SHARE_TOKENS {
        uuid id PK
        uuid consent_id FK
        varchar token_hash
        timestamptz expires_at
        timestamptz revoked_at
    }

    VERIFICATION_REQUESTS {
        uuid id PK
        uuid document_id FK
        varchar verification_status
        jsonb verification_result
        timestamptz verified_at
    }

    AUDIT_EVENTS {
        uuid id PK
        uuid tenant_id FK
        uuid actor_user_id
        varchar action
        jsonb metadata
        timestamptz created_at
    }

    JOBS {
        uuid id PK
        uuid tenant_id FK
        varchar job_type
        varchar status
        int attempts
        jsonb payload
        timestamptz created_at
    }
```

## 2.1 Data design decisions

| Entity | Aturan |
|--------|--------|
| Tenant | Batas isolasi organisasi |
| User | Identitas akun platform |
| Membership | Relasi user dan tenant |
| Institution | Profil organisasi kesehatan |
| Issuer | Identitas penerbit dokumen |
| Issuer Key | Public key dan masa berlaku |
| Document | Identitas logis dokumen |
| Document Version | File dan versi immutable |
| Document Signature | Evidence tanda tangan |
| Document Commitment | Bukti kriptografis untuk anchoring |
| Merkle Batch | Kumpulan commitment |
| Blockchain Anchor | Transaksi anchoring |
| Consent | Izin pembagian dokumen |
| Share Token | Token akses sementara |
| Verification Request | Riwayat verifikasi |
| Audit Event | Jejak aktivitas |

**Catatan desain penting\:**

- `document_version` tidak boleh di-update untuk mengubah konten dokumen yang sudah diterbitkan. Perubahan menghasilkan versi baru.
- `document_commitments` tidak boleh menyimpan data pasien.
- `share_tokens.token_hash` menyimpan hash token, bukan token asli.
- `audit_events` sebaiknya append-only.
- Semua tabel tenant-scoped harus mempunyai `tenant_id` secara eksplisit atau memiliki jalur ownership yang tervalidasi.
- Unique constraints dan foreign keys perlu mempertimbangkan `tenant_id` untuk mencegah relasi lintas tenant.
- Data pasien sebaiknya dipisahkan dari metadata dokumen umum dan menggunakan identitas pseudonim jika memungkinkan.

## 2.2 ERD SQL baseline

Contoh berikut bukan migration final. Codex perlu memeriksa constraint, indexing, RLS, dan strategi encryption sebelum menerapkannya.

```sql

CREATE EXTENSION IF NOT EXISTS pgcrypto;

CREATE TABLE tenants (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    name VARCHAR(200) NOT NULL,
    slug VARCHAR(100) NOT NULL UNIQUE,
    status VARCHAR(30) NOT NULL DEFAULT 'ACTIVE',
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE TABLE users (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    email VARCHAR(255) NOT NULL UNIQUE,
    password_hash TEXT,
    status VARCHAR(30) NOT NULL DEFAULT 'ACTIVE',
    created_at TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE TABLE memberships (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL REFERENCES tenants(id),
    user_id UUID NOT NULL REFERENCES users(id),
    role VARCHAR(50) NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    UNIQUE (tenant_id, user_id),
    UNIQUE (tenant_id, id)
);

CREATE TABLE institutions (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL REFERENCES tenants(id),
    name VARCHAR(255) NOT NULL,
    institution_type VARCHAR(50) NOT NULL,
    registration_number VARCHAR(100),
    status VARCHAR(30) NOT NULL DEFAULT 'PENDING',
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    UNIQUE (tenant_id, id)
);

CREATE TABLE issuers (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL REFERENCES tenants(id),
    institution_id UUID NOT NULL,
    issuer_code VARCHAR(100) NOT NULL,
    display_name VARCHAR(255) NOT NULL,
    status VARCHAR(30) NOT NULL DEFAULT 'PENDING',
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    FOREIGN KEY (tenant_id, institution_id)
      REFERENCES institutions(tenant_id, id),
    UNIQUE (tenant_id, id),
    UNIQUE (tenant_id, issuer_code)
);

CREATE TABLE documents (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL REFERENCES tenants(id),
    issuer_id UUID NOT NULL,
    document_code VARCHAR(120) NOT NULL,
    document_type VARCHAR(80) NOT NULL,
    lifecycle_status VARCHAR(40) NOT NULL DEFAULT 'DRAFT',
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    FOREIGN KEY (tenant_id, issuer_id)
      REFERENCES issuers(tenant_id, id),
    UNIQUE (tenant_id, id),
    UNIQUE (tenant_id, document_code)
);

CREATE TABLE document_versions (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL,
    document_id UUID NOT NULL,
    version_number INTEGER NOT NULL,
    storage_key TEXT NOT NULL,
    sha256 CHAR(64) NOT NULL,
    mime_type VARCHAR(100) NOT NULL,
    file_size BIGINT NOT NULL,
    issued_at TIMESTAMPTZ,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    FOREIGN KEY (tenant_id, document_id)
      REFERENCES documents(tenant_id, id),
    UNIQUE (tenant_id, id),
    UNIQUE (document_id, version_number)
);

CREATE TABLE document_signatures (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL,
    document_version_id UUID NOT NULL,
    provider_id UUID NOT NULL,
    signature_type VARCHAR(50) NOT NULL,
    evidence JSONB NOT NULL,
    verification_status VARCHAR(40) NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    FOREIGN KEY (tenant_id, document_version_id)
      REFERENCES document_versions(tenant_id, id)
);

CREATE TABLE document_commitments (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL,
    document_version_id UUID NOT NULL,
    algorithm VARCHAR(50) NOT NULL,
    commitment_value TEXT NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    FOREIGN KEY (tenant_id, document_version_id)
      REFERENCES document_versions(tenant_id, id),
    UNIQUE (tenant_id, id)
);

CREATE INDEX idx_documents_tenant_status
    ON documents(tenant_id, lifecycle_status);

CREATE INDEX idx_document_versions_document
    ON document_versions(document_id, version_number);

CREATE INDEX idx_commitments_version
    ON document_commitments(document_version_id);
```

---

# 3\. API Contract

Semua API menggunakan prefix `/api/v1`\.

Format\:

- JSON request/response.
- UUID untuk resource identifier.
- ISO-8601 UTC untuk timestamp.
- Bearer token untuk authenticated API.
- Idempotency-Key untuk operasi yang berpotensi dipanggil ulang.
- Cursor pagination untuk collection besar.

## 3.1 Standard Response

Success\:

```json
{
  "success": true,
  "data": {},
  "meta": {
    "request_id": "uuid",
    "timestamp": "2026-12-05T12:00:00Z"
  }
}
```

Error\:

```json
{
  "success": false,
  "error": {
    "code": "DOCUMENT_NOT_FOUND",
    "message": "Document not found",
    "details": []
  },
  "meta": {
    "request_id": "uuid"
  }
}
```

## 3.2 Authentication and Tenant

| Method | Endpoint | Description |
|--------|--------|--------|
| POST | `/auth/login` | Login |
| POST | `/auth/refresh` | Refresh token |
| POST | `/auth/logout` | Logout |
| GET | `/auth/me` | Current user |
| GET | `/tenants` | List accessible tenants |
| POST | `/tenants` | Create tenant |
| GET | `/tenants/{tenantId}` | Tenant detail |
| GET | `/tenants/{tenantId}/members` | List members |
| POST | `/tenants/{tenantId}/members` | Invite member |

Authentication provider should remain pluggable. Local credentials may be used in development, while production can support external identity providers.

## 3.3 Institution and Issuer

| Method | Endpoint | Description |
|--------|--------|--------|
| POST | `/institutions` | Register institution |
| GET | `/institutions` | List institutions |
| GET | `/institutions/{id}` | Institution detail |
| PATCH | `/institutions/{id}` | Update institution |
| POST | `/institutions/{id}/issuers` | Register issuer |
| GET | `/issuers/{id}` | Issuer detail |
| POST | `/issuers/{id}/keys` | Register public key |
| POST | `/issuers/{id}/keys/{keyId}/rotate` | Rotate key |

## 3.4 Signature Provider

| Method | Endpoint | Description |
|--------|--------|--------|
| GET | `/providers` | List providers |
| POST | `/providers` | Register provider |
| GET | `/providers/{id}` | Provider detail |
| PATCH | `/providers/{id}` | Update configuration |
| POST | `/providers/{id}/test` | Test connectivity |
| GET | `/providers/{id}/capabilities` | Provider capabilities |

Provider secrets must never be returned in API responses.

## 3.5 Document API

| Method | Endpoint | Description |
|--------|--------|--------|
| POST | `/documents` | Create document |
| GET | `/documents` | List documents |
| GET | `/documents/{id}` | Document detail |
| POST | `/documents/{id}/versions` | Upload new version |
| GET | `/documents/{id}/versions` | List versions |
| GET | `/documents/{id}/versions/{versionId}` | Version detail |
| POST | `/documents/{id}/issue` | Issue document |
| POST | `/documents/{id}/revoke` | Revoke document |
| POST | `/documents/{id}/supersede` | Supersede document |

### Create document

`POST /api/v1/documents`

```json
{
  "issuer_id": "uuid",
  "document_type": "LABORATORY_REPORT",
  "external_reference": "opaque-reference-001",
  "metadata": {
    "schema_version": "1.0"
  }
}
```

Patient identity or medical metadata should not be placed in generic public metadata.

### Issue document

`POST /api/v1/documents/{id}/issue`

```json
{
  "version_id": "uuid",
  "signature_provider_id": "uuid",
  "signing_mode": "INSTITUTIONAL"
}
```

Response\:

```json
{
  "success": true,
  "data": {
    "document_id": "uuid",
    "version_id": "uuid",
    "lifecycle_status": "ISSUED",
    "signature_status": "VALID",
    "anchor_status": "PENDING",
    "verification_url": "https://verify.example.com/v/opaque-id"
  }
}
```

The response may be `202 Accepted` when signing or issuance is asynchronous. The final response semantics should be fixed in the OpenAPI contract.

## 3.6 Verification API

| Method | Endpoint | Description |
|--------|--------|--------|
| POST | `/verifications` | Verify uploaded document |
| GET | `/verifications/{id}` | Verification detail |
| GET | `/public/verifications/{token}` | Public QR verification |

Example request\:

```json
{
  "document_id": "uuid",
  "version_id": "uuid",
  "verification_mode": "FULL"
}
```

Example result\:

```json
{
  "verification_id": "uuid",
  "overall_status": "VERIFIED",
  "checks": {
    "file_integrity": {
      "status": "VALID"
    },
    "digital_signature": {
      "status": "VALID",
      "provider_type": "INSTITUTIONAL"
    },
    "issuer_identity": {
      "status": "VERIFIED"
    },
    "certificate": {
      "status": "NOT_APPLICABLE"
    },
    "blockchain_proof": {
      "status": "CONFIRMED",
      "network": "solana"
    },
    "document_lifecycle": {
      "status": "ISSUED"
    }
  },
  "verified_at": "2026-12-05T12:00:00Z"
}
```

Use `NOT_APPLICABLE` when a check genuinely does not apply, and `NOT_CHECKED` when it could not be evaluated. Never silently convert unavailable checks to VALID.

## 3.7 Blockchain API

| Method | Endpoint | Description |
|--------|--------|--------|
| GET | `/anchors` | List anchor jobs |
| GET | `/anchors/{id}` | Anchor detail |
| GET | `/anchors/{id}/proof` | Get inclusion proof |
| POST | `/anchors/{id}/verify` | Verify anchor |

Anchor submission should normally be initiated internally by the job processor, not directly by a public client.

## 3.8 Patient Vault and Consent

| Method | Endpoint | Description |
|--------|--------|--------|
| GET | `/patients/me/documents` | Patient documents |
| POST | `/consents` | Create consent |
| GET | `/consents` | List consents |
| POST | `/consents/{id}/shares` | Create share |
| DELETE | `/shares/{id}` | Revoke share |
| GET | `/shares/{token}` | Access shared document |

Public share tokens must be random, high entropy, time-limited, and stored as hashes.

## 3.9 Audit API

| Method | Endpoint | Description |
|--------|--------|--------|
| GET | `/audit/events` | List audit events |
| GET | `/audit/events/{id}` | Audit detail |

Audit APIs must be restricted to authorized roles.

## 3.10 API Contract Rules

- All list endpoints support pagination.
- All mutation endpoints enforce authorization.
- Every tenant-scoped operation validates tenant ownership.
- Sensitive fields must be redacted.
- API error codes must be stable.
- Idempotency is required for document issuance, signing jobs, and anchor submission.
- Public endpoints must have rate limits.
- API specifications should be maintained in OpenAPI 3.1.
- API versioning must be backward compatible within a major version.

---

# 4\. Implementation Backlog Per Phase

Implementation should proceed through vertical slices, not simply completing every backend module before frontend work.

## Phase 0 - Engineering Foundation

### EPIC-001: Repository Foundation

- TASK-001: Initialize Rust workspace.
- TASK-002: Initialize Axum API.
- TASK-003: Initialize Next.js application.
- TASK-004: Configure environment management.
- TASK-005: Configure Docker Compose.
- TASK-006: Configure PostgreSQL.
- TASK-007: Configure MinIO.
- TASK-008: Add health and readiness endpoints.
- TASK-009: Configure tracing and structured logging.
- TASK-010: Setup CI pipeline.

Acceptance\:

- API and web start locally.
- Database migrations run.
- Health endpoints work.
- CI runs formatting, linting, and tests.

## Phase 1 - Identity and Multi-Tenancy

### EPIC-101: Authentication

- TASK-101: User entity.
- TASK-102: Authentication service.
- TASK-103: Login and refresh token.
- TASK-104: Logout/session invalidation.
- TASK-105: Current user API.
- TASK-106: Authentication UI.

### EPIC-102: Tenant Management

- TASK-107: Tenant schema.
- TASK-108: Tenant provisioning.
- TASK-109: Membership management.
- TASK-110: RBAC policy.
- TASK-111: Tenant context middleware.
- TASK-112: Tenant isolation tests.

Acceptance\:

- User can access only authorized tenants.
- Tenant data is isolated.
- Role permissions are enforced.
- Cross-tenant access tests pass.

## Phase 2 - Issuer and Trust Registry

### EPIC-201: Institution Management

- TASK-201: Institution CRUD.
- TASK-202: Institution status.
- TASK-203: Institution dashboard.
- TASK-204: Institution verification workflow.

### EPIC-202: Issuer Registry

- TASK-205: Issuer CRUD.
- TASK-206: Issuer public key registration.
- TASK-207: Issuer key lifecycle.
- TASK-208: Key rotation.
- TASK-209: Issuer trust status.
- TASK-210: Issuer registry UI.

Acceptance\:

- Institution can register an issuer.
- Issuer has a unique identifier.
- Public key lifecycle is tracked.
- Historical signatures remain verifiable after key rotation.

## Phase 3 - Document Engine

### EPIC-301: Document Storage

- TASK-301: Document schema.
- TASK-302: Document upload API.
- TASK-303: MinIO integration.
- TASK-304: File validation.
- TASK-305: SHA-256 hashing.
- TASK-306: Document metadata.
- TASK-307: Document list and detail UI.

### EPIC-302: Version Management

- TASK-308: Document version entity.
- TASK-309: Immutable version workflow.
- TASK-310: Supersession workflow.
- TASK-311: Revocation workflow.
- TASK-312: Lifecycle audit events.

Acceptance\:

- Documents can be uploaded and retrieved securely.
- Hash matches the uploaded binary.
- Issued versions cannot be silently overwritten.
- New revisions create new immutable versions.
- Revocation is visible in verification.

## Phase 4 - Signature Engine

### EPIC-401: Signature Abstraction

- TASK-401: Signature provider trait.
- TASK-402: Provider registry.
- TASK-403: Provider capability model.
- TASK-404: Institutional signing adapter.
- TASK-405: MedProof Native adapter.
- TASK-406: Signature evidence storage.
- TASK-407: Verification engine integration.

### EPIC-402: External Providers

- TASK-408: Research BSrE integration methods.
- TASK-409: BSrE adapter.
- TASK-410: External PSrE adapter framework.
- TASK-411: Certificate chain validation.
- TASK-412: Certificate expiration and revocation checks.

Acceptance\:

- Institutional signature can be created and verified.
- Invalid signatures are rejected.
- Provider capabilities are visible.
- External provider failures are reported accurately.
- Native signatures are not misrepresented as certified signatures.

## Phase 5 - Blockchain Proof Engine

### EPIC-501: Commitment

- TASK-501: Commitment schema.
- TASK-502: Randomized commitment generation.
- TASK-503: Merkle tree implementation.
- TASK-504: Merkle inclusion proof.

### EPIC-502: Solana Integration

- TASK-505: Solana client abstraction.
- TASK-506: Devnet integration.
- TASK-507: Anchor transaction submission.
- TASK-508: Transaction confirmation.
- TASK-509: Anchor status tracking.
- TASK-510: Retry and idempotency.
- TASK-511: Proof retrieval.
- TASK-512: Proof verification.

Acceptance\:

- A document commitment can be included in a Merkle batch.
- Batch root is anchored on Solana Devnet.
- Inclusion proof can be verified independently.
- Network failures do not corrupt document issuance.
- Blockchain outage does not prevent verification of other evidence.

## Phase 6 - Verification Portal

### EPIC-601: Verification Engine

- TASK-601: File hash verification.
- TASK-602: Signature verification.
- TASK-603: Issuer trust verification.
- TASK-604: Certificate status verification.
- TASK-605: Blockchain proof verification.
- TASK-606: Lifecycle verification.
- TASK-607: Normalized verification result.

### EPIC-602: Verification UI

- TASK-608: Public verification page.
- TASK-609: QR generation.
- TASK-610: QR scanning.
- TASK-611: Document upload verification.
- TASK-612: Verification result details.
- TASK-613: Verification history.

Acceptance\:

- Original document returns correct verification result.
- Modified document is rejected.
- Unknown issuer is clearly identified.
- Revoked document returns REVOKED.
- Missing evidence is not treated as valid.
- QR verification exposes no unnecessary patient data.

## Phase 7 - Patient Vault and Consent

### EPIC-701: Patient Vault

- TASK-701: Patient identity model.
- TASK-702: Document ownership mapping.
- TASK-703: Document library.
- TASK-704: Document preview.
- TASK-705: Patient access UI.

### EPIC-702: Consent

- TASK-706: Consent model.
- TASK-707: Secure share token.
- TASK-708: Expiration policy.
- TASK-709: Access revocation.
- TASK-710: Access audit.
- TASK-711: Sharing UI.

Acceptance\:

- Patient can access authorized documents.
- Share link expires correctly.
- Share access can be revoked.
- Every access is auditable.
- Unauthorized users cannot access private files.

## Phase 8 - Developer Platform

### EPIC-801: API Platform

- TASK-801: OpenAPI specification.
- TASK-802: API credential management.
- TASK-803: Rate limiting.
- TASK-804: Webhook framework.
- TASK-805: Webhook retry.
- TASK-806: API usage metrics.

### EPIC-802: SDK

- TASK-807: Rust SDK.
- TASK-808: TypeScript SDK.
- TASK-809: Integration examples.
- TASK-810: Sandbox environment.

Acceptance\:

- External applications can issue and verify documents through API.
- API credentials are revocable.
- Webhook delivery is retryable.
- SDK examples pass integration tests.

## Phase 9 - Enterprise and Production Readiness

### EPIC-901: Security Hardening

- TASK-901: Threat modeling.
- TASK-902: Security review.
- TASK-903: Key management integration.
- TASK-904: Tenant isolation penetration tests.
- TASK-905: Dependency and container scanning.
- TASK-906: Backup and disaster recovery.

### EPIC-902: Operations

- TASK-907: Prometheus metrics.
- TASK-908: Grafana dashboards.
- TASK-909: Alerting.
- TASK-910: Production deployment.
- TASK-911: Load testing.
- TASK-912: Runbooks.

Acceptance\:

- Security review completed.
- Backup restore tested.
- Load tests meet agreed targets.
- Operational alerts are configured.
- Production configuration is validated.

---

# 5\. Cross-Phase Engineering Rules

1. Every feature requires tests.
2. Every database change requires a migration.
3. Every API endpoint requires authorization tests.
4. Every tenant-scoped query requires tenant isolation validation.
5. Every signature operation requires a cryptographic test vector.
6. Every blockchain operation requires retry and idempotency tests.
7. Every public verification response requires privacy review.
8. No secret or private key may be committed to source control.
9. No production feature is considered complete without observability.
10. Architecture decisions must be documented through ADRs.

# 6\. Definition of Done

A task is complete when\:

- Implementation is complete.
- Unit tests pass.
- Integration tests pass where applicable.
- API documentation is updated.
- Database migration is included.
- Authorization and tenant isolation are tested.
- Error handling is implemented.
- Observability is added.
- Security implications are reviewed.
- Relevant documentation is updated.

# 7\. Codex Handoff Instructions

This document is an engineering baseline, not an immutable implementation specification.

Codex should\:

1. Inspect the existing repository before making changes.
2. Read PRD, SDD, ERD, API contract, and backlog.
3. Validate assumptions against current Rust ecosystem libraries.
4. Identify technical gaps and conflicting requirements.
5. Propose architecture improvements with rationale.
6. Create or update ADRs for material decisions.
7. Break implementation into small vertical slices.
8. Implement one phase at a time.
9. Run tests and report actual results.
10. Update documentation whenever the implementation differs from this baseline.

Codex must not invent completed integrations, production credentials, legal certifications, or successful blockchain transactions.

All external integrations must be implemented only after their real technical requirements and access constraints are verified.

---

# 4\. Implementation dependency map

Berikut urutan dependency yang saya sarankan. Walaupun backlog memiliki sembilan fase, jangan menganggap semuanya harus selesai berurutan secara kaku.

```mermaid

flowchart TD
    P0["Phase 0: Engineering Foundation"]
    P1["Phase 1: Identity & Multi-Tenancy"]
    P2["Phase 2: Institution & Issuer Registry"]
    P3["Phase 3: Document Engine"]
    P4["Phase 4: Signature Engine"]
    P5["Phase 5: Solana Proof Engine"]
    P6["Phase 6: Verification Portal"]
    P7["Phase 7: Patient Vault & Consent"]
    P8["Phase 8: Developer Platform"]
    P9["Phase 9: Production Readiness"]

    P0 --> P1
    P1 --> P2
    P2 --> P3
    P3 --> P4
    P3 --> P5
    P4 --> P6
    P5 --> P6
    P2 --> P7
    P3 --> P7
    P6 --> P8
    P7 --> P8
    P8 --> P9
```

**Satu rekomendasi penting\:** Phase 4 dan Phase 5 dapat dikerjakan secara paralel setelah Document Engine memiliki model commitment dan version yang stabil. Ini akan membantu mengurangi waktu development.

# 5\. Keputusan teknis yang sebaiknya Codex validasi

Sebelum langsung coding, ada beberapa hal yang sengaja saya biarkan terbuka\:

| Area | Baseline | Yang perlu divalidasi Codex |
|--------|--------|--------|
| Backend | Axum + Tokio | Library dan workspace structure |
| ORM / DB | SQLx | Transaction dan migration strategy |
| Job queue | PostgreSQL-backed awal | Apakah perlu Redis atau Kafka |
| Storage | MinIO | Multipart upload dan encryption |
| Auth | JWT / pluggable identity | Session, refresh, external IdP |
| Signature | Provider adapter | PAdES, CMS, X.509 support |
| Native signing | Ed25519 | Key custody dan signing policy |
| Blockchain | Solana | Anchor program vs transaction memo / commitment |
| Merkle | Merkle tree | Proof format dan domain separation |
| Interoperability | HL7 FHIR | DocumentReference dan Provenance mapping |

Khusus Solana, saya menyarankan Codex membandingkan dua pendekatan\:

- **Transaction-based anchoring\:** mencatat commitment dengan mekanisme transaksi sederhana.
- **Anchor program\:** menggunakan program Solana khusus untuk menyimpan dan memvalidasi commitment.

Tidak perlu membuat smart contract kompleks pada awalnya. Pilih mekanisme yang paling sederhana tetapi dapat diverifikasi secara independen.

# 6\. Cara menyerahkan dokumen ini ke Codex

Saya menyarankan struktur dokumentasi di repository seperti berikut\:

```text
medproof/
└── docs/
    ├── PRD.md
    ├── SDD.md
    ├── ERD.md
    ├── API-CONTRACT.md
    ├── IMPLEMENTATION-BACKLOG.md
    ├── SECURITY.md
    ├── DEVELOPMENT-GUIDE.md
    └── adr/
        ├── ADR-001-modular-monolith.md
        ├── ADR-002-solana.md
        ├── ADR-003-signature-provider.md
        └── ADR-004-data-privacy.md
```

Gunakan instruksi awal berikut ketika mulai mengerjakan repository dengan Codex\:

**document: **

# Codex Project Initialization - MedProof

You are the lead software architect and senior Rust engineer responsible for developing MedProof.

Before implementing anything, inspect the repository and read all project documentation under `/docs`.

## Product Context

MedProof is an open-core, multi-tenant digital trust infrastructure for healthcare documents.

It supports:
- Healthcare institutions.
- Hospitals.
- Clinics.
- Laboratories.
- Patients.
- External verifiers.
- Healthcare software developers.

Core capabilities:
- Document issuance.
- Multi-provider digital signature verification.
- Institutional cryptographic signing.
- Document provenance.
- Document lifecycle management.
- Patient document vault.
- Consent-based sharing.
- Independent verification.
- Solana-based proof anchoring.

## Initial Technology Direction

- Rust.
- Axum.
- Tokio.
- SQLx.
- PostgreSQL.
- MinIO / S3.
- Next.js.
- TypeScript.
- Solana.
- Docker Compose.

## Engineering Instructions

1. Do not start by generating the entire application.
2. Inspect and validate the architecture first.
3. Identify ambiguities, missing requirements, and technical risks.
4. Validate the Rust libraries and APIs before selecting dependencies.
5. Propose an implementation plan with vertical slices.
6. Maintain backward compatibility where appropriate.
7. Use database migrations.
8. Write unit and integration tests.
9. Enforce tenant isolation.
10. Never store patient PII or raw medical documents on-chain.
11. Never store private signing keys in plaintext.
12. Never claim an external signature provider integration works without testing it.
13. Keep blockchain and signature providers behind abstractions.
14. Document material architecture changes using ADRs.
15. Update project documentation when implementation decisions change.

## Initial Assignment

Perform a repository and architecture assessment.

Deliver:
- Repository assessment.
- Architecture gap analysis.
- Proposed folder structure.
- Dependency recommendations with rationale.
- Database schema review.
- Security and privacy review.
- Phase 0 implementation plan.
- Updated technical decisions where necessary.

Do not implement Phase 1 until the assessment and Phase 0 plan are reviewed.

## 7\. Rekomendasi urutan pengerjaan

Saya akan memprioritaskan tiga milestone awal\:

1. **Milestone 1 - Foundation**
   
   Rust workspace, Axum, Next.js, PostgreSQL, MinIO, Docker Compose, authentication, dan tenant isolation.
   
   (Prioritas pertama)
2. **Milestone 2 - Document Trust Core**
   
   Institution, issuer registry, document issuance, SHA-256, institutional signing, document lifecycle, dan verification portal.
3. **Milestone 3 - Blockchain and Ecosystem**
   
   Merkle commitment, Solana anchoring, proof verification, signature adapters, patient vault, dan developer API.

**Kesimpulan\:** baseline ini sudah cukup untuk memulai repository assessment dan engineering foundation. Namun, Codex tetap perlu memvalidasi detail kriptografi, format signature, legal trust policy, dan integrasi Solana sebelum mengunci implementasi.

Saran saya, jangan mulai dengan membangun seluruh fitur platform sekaligus. Mulai dari satu vertical slice yang benar-benar bekerja: **institusi mendaftarkan issuer → menerbitkan dokumen PDF → menandatangani → membuat proof → pihak eksternal memverifikasi dokumen tersebut.** Setelah alur ini solid, fitur lain dapat berkembang di atas fondasi yang sama.



---
Powered by [ChatGPT Exporter](https://www.chatgptexporter.com)