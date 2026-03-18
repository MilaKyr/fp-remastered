import { Buffer } from 'buffer';

function str2ab(str) {
    const buf = new ArrayBuffer(str.length);
    const bufView = new Uint8Array(buf);
    for (let i = 0, strLen = str.length; i < strLen; i++) {
        bufView[i] = str.charCodeAt(i);
    }
    return buf;
}


export async function decryptData(user_data, encodedKey, wrapKey) {
    const pemHeader = "-----BEGIN PRIVATE KEY-----";
    const pemFooter = "-----END PRIVATE KEY-----";
    const pemContents = wrapKey.substring(
        pemHeader.length,
        wrapKey.length - pemFooter.length,
    );
    
    const binaryDerString = window.atob(pemContents);
    const binaryDer = str2ab(binaryDerString);
    const key = await crypto.subtle.importKey(
        "pkcs8",
        binaryDer,
        {
            name: "RSA-OAEP",
            hash: "SHA-256",
        },
        true,
        ["unwrapKey"],
    );
    const bufferSymKey = Buffer.from(encodedKey, 'base64');
    const decryptedSymKey = await crypto.subtle.unwrapKey("raw", bufferSymKey, key, { name: 'RSA-OAEP' },
        { name: "AES-CBC" }, false, ["decrypt"],
    );
    await decodeProfileData(user_data, decryptedSymKey);
    return user_data;

}

async function decrypt(ciphertext, key) {
    let info = ciphertext.split(".");
    let iv = Buffer.from(info[1], "hex");
    const encrypted = await window.crypto.subtle.decrypt(
        { name: "AES-CBC", iv }, key, Buffer.from(ciphertext, "hex"));
    const textDecoder = new TextDecoder("utf-8");
    return textDecoder.decode(encrypted);
}

export async function decodeProfileData(profile, decryptedSymKey) {
    
    if (profile.photo) {
        profile.photo_decoded = await decrypt(profile.photo, decryptedSymKey);
    }

    if (profile.title) {
        profile.title_decoded = await decrypt(profile.title, decryptedSymKey);
    }

    if (profile.name) {
        profile.name_decoded = await decrypt(profile.name, decryptedSymKey);
    }

    if (profile.surname) {
        profile.surname_decoded = await decrypt(profile.surname, decryptedSymKey);
    }

    if (profile.username) {
        profile.username_decoded = await decrypt(profile.username, decryptedSymKey);
    }

    if (profile.gender) {
        profile.gender_decoded = await decrypt(profile.gender, decryptedSymKey);
    }

    if (profile.occupation) {
        profile.occupation_decoded = await decrypt(profile.occupation, decryptedSymKey);
    }

    if (profile.date_of_birth) {
        profile.date_of_birth_decoded = await decrypt(profile.date_of_birth, decryptedSymKey);
        profile.date_of_birth_decoded = new Date(profile.date_of_birth_decoded).toLocaleDateString("en-GB");
    }

    if (profile.company) {
        profile.company_decoded = await decrypt(profile.company, decryptedSymKey);
    }

    if (profile.email) {
        profile.email_decoded = await decrypt(profile.email, decryptedSymKey);
    }

    if (profile.phone) {
        profile.phone_decoded = await decrypt(profile.phone, decryptedSymKey);
    }

    if (profile.address) {
        if (profile.address.country) {
            profile.address.country_decoded = await decrypt(profile.address.country, decryptedSymKey);
        }

        if (profile.address.city) {
            profile.address.city_decoded = await decrypt(profile.address.city, decryptedSymKey);
        }

        if (profile.address.street) {
            profile.address.street_decoded = await decrypt(profile.address.street, decryptedSymKey);
        }

        if (profile.address.street_number) {
            profile.address.street_number_decoded = await decrypt(profile.address.street_number, decryptedSymKey);
        }

    }
    return profile;
}

