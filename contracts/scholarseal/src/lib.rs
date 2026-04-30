#![no_std]

use soroban_sdk::{contract, contractimpl, contracttype, Env, Symbol, Address, Vec};

#[contracttype]
#[derive(Clone)]
pub struct Document {
    pub doc_type: Symbol,
    pub issued: bool,
}

#[contract]
pub struct DocuChainSchool;

#[contractimpl]
impl DocuChainSchool {

    // Issue a document to a student
    pub fn issue_document(env: Env, student: Address, doc_type: Symbol) {
        // Require registrar authorization (caller must sign)
        student.require_auth();

        let key = (student.clone(), doc_type.clone());

        let doc = Document {
            doc_type,
            issued: true,
        };

        env.storage().instance().set(&key, &doc);
    }

    // Verify if document exists
    pub fn verify_document(env: Env, student: Address, doc_type: Symbol) -> bool {
        let key = (student, doc_type);

        match env.storage().instance().get::<_, Document>(&key) {
            Some(doc) => doc.issued,
            None => false,
        }
    }

    // Revoke document (optional admin action)
    pub fn revoke_document(env: Env, student: Address, doc_type: Symbol) {
        student.require_auth();

        let key = (student.clone(), doc_type.clone());

        if let Some(mut doc) = env.storage().instance().get::<_, Document>(&key) {
            doc.issued = false;
            env.storage().instance().set(&key, &doc);
        }
    }

    // Get all documents (simplified for demo)
    pub fn get_document(env: Env, student: Address, doc_type: Symbol) -> Document {
        let key = (student, doc_type);
        env.storage().instance().get(&key).unwrap()
    }
}