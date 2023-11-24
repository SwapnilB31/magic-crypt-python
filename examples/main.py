from magic_crypt_python import decrypt_base64_to_string, decrypt_bytes_to_bytes, encrypt_bytes_to_bytes, encrypt_to_base64
import json


KEY = "No Nut November"

def main():
    """
    Example 1
    This example demonstrates hwo to encrypt string and decrypt them back.
    Use this for encrypting and decrypting string data
    """

    header = """
    =============================================================
                            EXAMPLE 1
    =============================================================
    """

    print(header)

    plain_text = "This string was created in Python"
    cypher_text = encrypt_to_base64(plain_text,KEY)
    print(f"{cypher_text=}")

    decrypted_text = decrypt_base64_to_string(cypher_text,KEY)
    print(f"{decrypted_text=}")

    """
    Example 2
    This example shows hpw to encrypt bytes of data and then retrive them back
    """

    header = """
    =============================================================
                            EXAMPLE 2
    =============================================================
    """

    print(header)

    plain_text = json.dumps({
        'a': 1,
        'b': 2
    })

    plain_bytes = bytes(plain_text,encoding='utf-8')

    print(f"{plain_bytes=}")

    encrypted_bytes = bytes(encrypt_bytes_to_bytes(plain_bytes,KEY))

    print(f"{encrypted_bytes=}")

    decrypted_bytes = bytes(decrypt_bytes_to_bytes(encrypted_bytes,KEY))

    print(f"{decrypted_bytes=}")

    decrypted_text = str(decrypted_bytes,'utf-8')

    print(f"{json.loads(decrypted_text)=}")



if __name__ == "__main__":
    main()

