/* ALTCHA v1-compatible solver. Runs off the UI thread, including LAN HTTP. */
importScripts("vendor/sha256.js");

self.onmessage = ({data: challenge}) => {
    if (challenge.algorithm !== "SHA-256" || !Number.isInteger(challenge.maxnumber) ||
        challenge.maxnumber < 0 || challenge.maxnumber > 100000) {
        self.postMessage({error: true});
        return;
    }
    for (let number = 0; number <= challenge.maxnumber; number++) {
        if (self.sha256(challenge.salt + number) === challenge.challenge) {
            const {algorithm, salt, signature} = challenge;
            self.postMessage({algorithm, salt, signature, challenge: challenge.challenge, number});
            return;
        }
    }
    self.postMessage({error: true});
};
