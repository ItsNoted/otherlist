"""Local ALTCHA v1-compatible proof of work, bound to the submission nonce."""

import base64
import binascii
import hashlib
import hmac
import json
import secrets
import time

MAX_NUMBER = 100_000
CHALLENGE_AGE = 7200


def signature(secret, challenge):
    return hmac.new(secret.encode(), challenge.encode(), hashlib.sha256).hexdigest()


def create_challenge(secret):
    salt = f"{secrets.token_hex(16)}?expires={int(time.time()) + CHALLENGE_AGE}&"
    number = secrets.randbelow(MAX_NUMBER + 1)
    challenge = hashlib.sha256(f"{salt}{number}".encode()).hexdigest()
    return {
        "algorithm": "SHA-256", "challenge": challenge, "salt": salt,
        "signature": signature(secret, challenge), "maxnumber": MAX_NUMBER,
    }


def verify_solution(encoded, expected, secret):
    if not isinstance(expected, dict) or not encoded or len(encoded) > 2048:
        return False
    try:
        proof = json.loads(base64.b64decode(encoded, validate=True))
        if not isinstance(proof, dict):
            return False
        if any(proof.get(key) != expected[key] for key in (
            "algorithm", "challenge", "salt", "signature",
        )):
            return False
        number = proof.get("number")
        if type(number) is not int or not 0 <= number <= expected["maxnumber"]:
            return False
        expires = int(expected["salt"].split("?expires=", 1)[1].rstrip("&"))
        if expires < time.time():
            return False
        target = expected["challenge"]
        if not hmac.compare_digest(signature(secret, target), expected["signature"]):
            return False
        actual = hashlib.sha256(f"{expected['salt']}{number}".encode()).hexdigest()
        return hmac.compare_digest(actual, target)
    except (ValueError, TypeError, KeyError, IndexError, binascii.Error):
        return False


def honeypot_filled(data):
    return any(value.strip() for value in data.getlist("contact_website"))
