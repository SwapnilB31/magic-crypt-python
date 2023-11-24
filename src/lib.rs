use pyo3::prelude::*;
use magic_crypt::{new_magic_crypt, MagicCryptTrait};


#[pyfunction(name="encrypt_bytes_to_bytes", )]
pub fn encrypt_bytes_to_bytes(data: &[u8], key: String) -> Vec<u8> {
    let mc = new_magic_crypt!(key,256);

    let cypher_text = mc.encrypt_bytes_to_bytes(data);

    return cypher_text
}

#[pyfunction(name="encrypt_to_base64")]
pub fn encrypt_to_base64(data: String, key: String) -> String {
    let mc = new_magic_crypt!(key,256);

    let cypher_text = mc.encrypt_str_to_base64(data);

    return cypher_text
}

#[pyfunction(name="decrypt_bytes_to_bytes")]
pub fn decrypt_bytes_to_bytes(encrypted_bytes: &[u8], key: String) -> Vec<u8> {
    let mc = new_magic_crypt!(key,256);

    let decrypted_bytes = match mc.decrypt_bytes_to_bytes(encrypted_bytes) {
        Ok(data) => Vec::from(data),
        Err(err) => vec![] 
    };

    return decrypted_bytes;
}

#[pyfunction(name="decrypt_base64_to_string")]
pub fn decrypt_base64_to_string(cypher_text: String, key: String) -> String {
    let mc = new_magic_crypt!(key,256);

    let decrypted_text = match mc.decrypt_base64_to_string(cypher_text) {
        Ok(data) => data,
        Err(err) => "".to_owned() 
    };

    return decrypted_text;
}


#[pymodule]
pub fn magic_crypt_python(_py: Python, m: &PyModule) -> PyResult<()> {

    m.add_function(wrap_pyfunction!(encrypt_bytes_to_bytes,m)?)?;
    m.add_function(wrap_pyfunction!(encrypt_to_base64,m)?)?;
    m.add_function(wrap_pyfunction!(decrypt_bytes_to_bytes,m)?)?;
    m.add_function(wrap_pyfunction!(decrypt_base64_to_string,m)?)?;


    Ok(())
}