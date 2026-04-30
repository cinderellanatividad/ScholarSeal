#![cfg(test)]

use soroban_sdk::{Env, Symbol, Address};
use crate::{DocuChainSchool, DocuChainSchoolClient};

#[test]
fn test_issue_document_success() {
    let env = Env::default();
    let contract_id = env.register_contract(None, DocuChainSchool);
    let client = DocuChainSchoolClient::new(&env, &contract_id);

    let student = Address::generate(&env);
    let doc = Symbol::new(&env, "TRANSCRIPT");

    client.issue_document(&student, &doc);
    let result = client.verify_document(&student, &doc);

    assert!(result);
}

#[test]
fn test_verify_nonexistent_document() {
    let env = Env::default();
    let contract_id = env.register_contract(None, DocuChainSchool);
    let client = DocuChainSchoolClient::new(&env, &contract_id);

    let student = Address::generate(&env);
    let doc = Symbol::new(&env, "DIPLOMA");

    let result = client.verify_document(&student, &doc);

    assert!(!result);
}

#[test]
fn test_revoke_document() {
    let env = Env::default();
    let contract_id = env.register_contract(None, DocuChainSchool);
    let client = DocuChainSchoolClient::new(&env, &contract_id);

    let student = Address::generate(&env);
    let doc = Symbol::new(&env, "TRANSCRIPT");

    client.issue_document(&student, &doc);
    client.revoke_document(&student, &doc);

    let result = client.verify_document(&student, &doc);

    assert!(!result);
}

#[test]
fn test_state_after_issue() {
    let env = Env::default();
    let contract_id = env.register_contract(None, DocuChainSchool);
    let client = DocuChainSchoolClient::new(&env, &contract_id);

    let student = Address::generate(&env);
    let doc = Symbol::new(&env, "CERT");

    client.issue_document(&student, &doc);
    let stored = client.get_document(&student, &doc);

    assert!(stored.issued);
}

#[test]
fn test_duplicate_issue_overwrites() {
    let env = Env::default();
    let contract_id = env.register_contract(None, DocuChainSchool);
    let client = DocuChainSchoolClient::new(&env, &contract_id);

    let student = Address::generate(&env);
    let doc = Symbol::new(&env, "CERT");

    client.issue_document(&student, &doc);
    client.issue_document(&student, &doc);

    let result = client.verify_document(&student, &doc);

    assert!(result);
}