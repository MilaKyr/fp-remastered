import crypto, { KeyObject } from "crypto";
import hkdf from "js-crypto-hkdf";
import { ApiProfile, UploadProfile, FormValues, ApiGdprProfile } from "@/app/components/profiles/types";
import { ClientClaims, getScopeIds, ScopeIDs } from "@/app/(auth)/utils";
import { SharedProfileAPI } from "../components/consent/types";
import { DashboardUser } from "@/app/components/dashboard/types";
import { RandomProfile } from "@/app/components/profiles/random";


export interface ConsentClaim {
    scope_type_id: number,
    scope_type: string,
    value: string,
    original_value: string,
}

export interface newConsent {
    rp_id: string;
    profile_id: string;
    key?: string;
    scopes?: ConsentClaim[],
}

async function getMasterKey(password: string, email: string): Promise<Buffer<ArrayBuffer>> {
    return new Promise(function (resolve, reject) {
        crypto.pbkdf2(password, email, 600000, 64, 'sha512', (err, derivedKey) => {
            if (err) reject(err);
            resolve(derivedKey)
        })
    });
}

async function hashMasterKey(key: Buffer<ArrayBuffer>, password: string): Promise<Buffer<ArrayBuffer>> {
    return new Promise(function (resolve, reject) {
        crypto.pbkdf2(key, password, 600000, 64, 'sha256', (err, derivedKey) => {
            if (err) reject(err);
            resolve(derivedKey)
        })
    });
}

export async function encryptSymmetricKey(
    stretchedKey: Uint8Array<ArrayBufferLike>,
    data: CryptoKey,
): Promise<string> {
    const iv = crypto.randomBytes(16);
    let dataBuffer = await window.crypto.subtle.exportKey("raw", data);
    const dataBufferArray = new Uint8Array(dataBuffer);

    const cipher = crypto.createCipheriv('aes-256-cbc', Buffer.from(stretchedKey.buffer), iv);
    let protectedSymmetricKey = cipher.update(dataBufferArray, undefined, "hex")
    protectedSymmetricKey += cipher.final('hex');
    protectedSymmetricKey += ":";
    protectedSymmetricKey += Buffer.from(iv.buffer).toString("hex");;
    return protectedSymmetricKey;
}


export async function encryptSymmetricKeyRSA(
    rsaKey: CryptoKey,
    data: CryptoKey,
): Promise<string> {
    const iv = crypto.randomBytes(16);
    let dataBuffer = await window.crypto.subtle.exportKey("raw", data);
    const dataBufferArray = new Uint8Array(dataBuffer);

    const cipher = crypto.createCipheriv('rsa', KeyObject.from(rsaKey), null);
    let protectedSymmetricKey = cipher.update(dataBufferArray, undefined, "hex")
    protectedSymmetricKey += cipher.final('hex');
    protectedSymmetricKey += ":";
    protectedSymmetricKey += Buffer.from(iv.buffer).toString("hex");;
    return protectedSymmetricKey;
}

export async function getMasterKeyHash(password: string, email: string): Promise<string> {
    const masterKey = await getMasterKey(password, email);
    const hashed = await hashMasterKey(masterKey, password);
    return hashed.toString("hex")
};

export async function createSymmetricKey(): Promise<CryptoKey> {
    return await window.crypto.subtle.generateKey({ name: "AES-CBC", length: 256 },
        true,
        ["encrypt", "decrypt"],
    );
}

export async function createEncryptedKey(password: string, email: string): Promise<string> {
    const symmetricKey = await createSymmetricKey();
    return await encryptKey(password, email, symmetricKey)
}

export async function getStretchedhMasterKey(password: string, email: string): Promise<Uint8Array<ArrayBufferLike>> {
    const masterKey = await getMasterKey(password, email);
    return await stretchMasterKey(masterKey);
}

export async function stretchMasterKey(masterKey: Buffer<ArrayBuffer>): Promise<Uint8Array<ArrayBufferLike>> {
    let enc = new TextEncoder();
    let { key } = await hkdf.compute(masterKey, 'SHA-256', 32, 'secret_info', enc.encode('secret_salt'));
    // let { key } = await hkdf.compute(masterKey, 'SHA-256', 32, `${process.env.NEXT_PUBLIC_HKDF_INFO}`, enc.encode(`${process.env.NEXT_PUBLIC_HKDF_SALT}`));
    return key;
}

export async function encrypt(message: string, key: CryptoKey, algorithm?: string | undefined): Promise<string> {
    const alg = algorithm ? algorithm : "AES-CBC";
    let enc = new TextEncoder();
    const iv = crypto.randomBytes(16);
    const encrypted = await window.crypto.subtle.encrypt(
        { name: alg, iv }, key, enc.encode(message));
    let res = Buffer.from(encrypted).toString("hex");
    res += ".";
    res += Buffer.from(iv.buffer).toString("hex");
    return res;
}

export async function decryptValue(ciphertext: string): Promise<string | undefined> {
    let userKey = localStorage.getItem("userKey");
    let storedStretchedMasterKey = localStorage.getItem("stretchedMasterKey");
    if (storedStretchedMasterKey && userKey) {
        const stretchedMasterKey = Buffer.from(storedStretchedMasterKey, "hex");
        let decryptedKey = await decryptSymmetricKey(stretchedMasterKey, userKey);
        return await decrypt(ciphertext, decryptedKey);
    }
}

export async function encryptValues(plaintexts: string[]): Promise<string[] | undefined> {
    let userKey = localStorage.getItem("userKey");
    let storedStretchedMasterKey = localStorage.getItem("stretchedMasterKey");
    if (storedStretchedMasterKey && userKey) {
        const stretchedMasterKey = Buffer.from(storedStretchedMasterKey, "hex");
        let decryptedKey = await decryptSymmetricKey(stretchedMasterKey, userKey);
        let ciphertexts = [];
        for (var i = 0; i < plaintexts.length; i++) {
            ciphertexts.push(
                await encrypt(plaintexts[i], decryptedKey)
            )
        }
        return ciphertexts;
    }
    return;
}

export async function encryptValue(plaintext: string): Promise<string | undefined> {
    let userKey = localStorage.getItem("userKey");
    let storedStretchedMasterKey = localStorage.getItem("stretchedMasterKey");
    if (storedStretchedMasterKey && userKey) {
        const stretchedMasterKey = Buffer.from(storedStretchedMasterKey, "hex");
        let decryptedKey = await decryptSymmetricKey(stretchedMasterKey, userKey);
        return await encrypt(plaintext, decryptedKey);
    }
    return;
}

export async function validPassword(password: string, email: string): Promise<boolean> {
    let storedStretchedMasterKey = localStorage.getItem("stretchedMasterKey");
    if (storedStretchedMasterKey) {
        const stretchedMasterKey = Buffer.from(storedStretchedMasterKey, "hex");
        let newStretchedMasterKey = await getStretchedhMasterKey(password, email);
        return Buffer.compare(newStretchedMasterKey, stretchedMasterKey) === 0;
    }
    return false;
}


export async function decrypt(ciphertext: string, key: CryptoKey): Promise<string> {
    let info = ciphertext.split(".");
    let iv = Buffer.from(info[1], "hex");
    const encrypted = await window.crypto.subtle.decrypt(
        { name: "AES-CBC", iv }, key, Buffer.from(ciphertext, "hex"));
    const textDecoder = new TextDecoder("utf-8");
    return textDecoder.decode(encrypted);
}

async function encryptKey(
    password: string,
    email: string,
    key: CryptoKey,
): Promise<string> {
    const masterKey = await getMasterKey(password, email);
    const stretchedMasterKey = await stretchMasterKey(Buffer.from(masterKey.buffer));
    return await encryptSymmetricKey(stretchedMasterKey, key);
}

export async function reEncryptKeyWithEmail(
    password: string,
    email: string,
    newEmail: string,
    key: string,
): Promise<string> {
    const oldMasterKey = await getMasterKey(password, email);
    const oldStretchedMasterKey = await stretchMasterKey(Buffer.from(oldMasterKey.buffer));
    const plainSymmetricKey = await decryptSymmetricKey(oldStretchedMasterKey, key);
    const newMasterKey = await getMasterKey(password, newEmail);
    const newStretchedMasterKey = await stretchMasterKey(Buffer.from(newMasterKey.buffer));
    return await encryptSymmetricKey(newStretchedMasterKey, plainSymmetricKey);
}

export async function reEncryptKeyWithPassword(
    password: string,
    newPassword: string,
    email: string,
    key: string,
): Promise<string> {
    const oldMasterKey = await getMasterKey(password, email);
    const oldStretchedMasterKey = await stretchMasterKey(Buffer.from(oldMasterKey.buffer));
    const plainSymmetricKey = await decryptSymmetricKey(oldStretchedMasterKey, key);
    const newMasterKey = await getMasterKey(newPassword, email);
    const newStretchedMasterKey = await stretchMasterKey(Buffer.from(newMasterKey.buffer));
    return await encryptSymmetricKey(newStretchedMasterKey, plainSymmetricKey);
}

export async function decryptKey(
    password: string,
    email: string,
    cipherKey: string,
): Promise<CryptoKey> {
    const masterKey = await getMasterKey(password, email);
    const stretchedMasterKey = await stretchMasterKey(Buffer.from(masterKey.buffer));
    return await decryptSymmetricKey(stretchedMasterKey, cipherKey);
}


export async function decryptSymmetricKey(
    stretchedKey: Uint8Array<ArrayBufferLike>,
    data: string,
): Promise<CryptoKey> {
    const info = data.split(":");
    let iv = Buffer.from(info[1], "hex");
    const decipher = crypto.createDecipheriv('aes-256-cbc', Buffer.from(stretchedKey), iv);
    let decryptedSymmetrciKeyP1 = decipher.update(data, 'hex',)
    let decryptedSymmetrciKeyP2 = decipher.final();
    let decryptedSymmetrciKey = Buffer.concat([decryptedSymmetrciKeyP1, decryptedSymmetrciKeyP2]);
    return await window.crypto.subtle.importKey("raw", decryptedSymmetrciKey, {
        name: "AES-CBC",
        length: 256,
    }, true, ['decrypt', "encrypt"]);
}


export async function decryptProfiles(profiles: ApiProfile[]): Promise<ApiProfile[] | null> {
    let userKey = localStorage.getItem("userKey");
    let storedStretchedMasterKey = localStorage.getItem("stretchedMasterKey");
    if (storedStretchedMasterKey && userKey) {
        const stretchedMasterKey = Buffer.from(storedStretchedMasterKey, "hex");
        let decryptedKey = await decryptSymmetricKey(stretchedMasterKey, userKey);
        let toReturn = [];
        for (var i = 0; i < profiles.length; i++) {
            let profile = profiles[i];
            const decryptedProfile = await decryptProfileWithKey(profile, decryptedKey);
            toReturn.push(decryptedProfile);
        }
        return toReturn;
    }
    return null;
}

export async function decryptGdprProfiles(profiles: ApiGdprProfile[]): Promise<ApiGdprProfile[] | null> {
    let userKey = localStorage.getItem("userKey");
    let storedStretchedMasterKey = localStorage.getItem("stretchedMasterKey");
    if (storedStretchedMasterKey && userKey) {
        const stretchedMasterKey = Buffer.from(storedStretchedMasterKey, "hex");
        let decryptedKey = await decryptSymmetricKey(stretchedMasterKey, userKey);
        let toReturn = [];
        for (var i = 0; i < profiles.length; i++) {
            let profile = profiles[i];
            const decryptedProfile = await decryptGdprProfileWithKey(profile, decryptedKey);
            toReturn.push(decryptedProfile);
        }
        return toReturn;
    }
    return null;
}

export async function decryptGdprProfile(profile: ApiGdprProfile): Promise<ApiGdprProfile | null> {
    let userKey = localStorage.getItem("userKey");
    let storedStretchedMasterKey = localStorage.getItem("stretchedMasterKey");
    if (storedStretchedMasterKey && userKey) {
        const stretchedMasterKey = Buffer.from(storedStretchedMasterKey, "hex");
        let decryptedKey = await decryptSymmetricKey(stretchedMasterKey, userKey);
        const decryptedProfile = await decryptGdprProfileWithKey(profile, decryptedKey);
        return decryptedProfile;
    }
    return null;
}

export async function decryptDashboardUser(user: DashboardUser): Promise<DashboardUser | null> {
    let userKey = localStorage.getItem("userKey");
    let storedStretchedMasterKey = localStorage.getItem("stretchedMasterKey");
    if (storedStretchedMasterKey && userKey) {
        const stretchedMasterKey = Buffer.from(storedStretchedMasterKey, "hex");
        let decryptedKey = await decryptSymmetricKey(stretchedMasterKey, userKey);
        const newUser = await decryptUser(user, decryptedKey);
        return newUser;
    }
    return null;
}


export async function decryptProfile(profile: ApiProfile): Promise<ApiProfile | null> {
    let userKey = localStorage.getItem("userKey");
    let storedStretchedMasterKey = localStorage.getItem("stretchedMasterKey");
    if (storedStretchedMasterKey && userKey) {
        const stretchedMasterKey = Buffer.from(storedStretchedMasterKey, "hex");
        let decryptedKey = await decryptSymmetricKey(stretchedMasterKey, userKey);
        return await decryptProfileWithKey(profile, decryptedKey);
    }
    return null;
}

export async function decryptSharedProfile(profile: SharedProfileAPI): Promise<SharedProfileAPI | null> {
    let userKey = localStorage.getItem("userKey");
    let storedStretchedMasterKey = localStorage.getItem("stretchedMasterKey");
    if (storedStretchedMasterKey && userKey) {
        const stretchedMasterKey = Buffer.from(storedStretchedMasterKey, "hex");
        let decryptedKey = await decryptSymmetricKey(stretchedMasterKey, userKey);
        return await decryptSharedProfileWithKey(profile, decryptedKey);
    }
    return null;
}

async function decryptUser(user: DashboardUser, key: CryptoKey): Promise<DashboardUser> {
    if (user.name) {
        let decrypted = await decrypt(user.name, key);
        if (decrypted) {
            user.name = decrypted;
        }
    }
    if (user.username) {
        let decrypted = await decrypt(user.username, key);
        if (decrypted) {
            user.username = decrypted;
        }
    }
    if (user.photo) {
        let decrypted = await decrypt(user.photo, key);
        if (decrypted) {
            user.photo = decrypted;
        }
    }

    return user;
}



export async function decryptProfileWithKey(profile: ApiProfile, key: CryptoKey): Promise<ApiProfile> {

    if (profile.name) {
        let decrypted = await decrypt(profile.name.value, key);
        if (decrypted) {
            profile.name.value = decrypted;
        }
    }

    if (profile.title) {
        let decrypted = await decrypt(profile.title.value, key);
        if (decrypted) {
            profile.title.value = decrypted;
        }
    }

    if (profile.surname) {
        let decrypted = await decrypt(profile.surname.value, key);
        if (decrypted) {
            profile.surname.value = decrypted;
        }
    }

    if (profile.email) {
        let decrypted = await decrypt(profile.email.value, key);
        if (decrypted) {
            profile.email.value = decrypted;
        }
    }

    if (profile.username) {
        let decrypted = await decrypt(profile.username.value, key);
        if (decrypted) {
            profile.username.value = decrypted;
        }
    }

    if (profile.date_of_birth) {
        let decrypted = await decrypt(profile.date_of_birth.value, key);
        if (decrypted) {
            profile.date_of_birth.value = decrypted;
        }
    }

    if (profile.gender) {
        let decrypted = await decrypt(profile.gender.value, key);
        if (decrypted) {
            profile.gender.value = decrypted;
        }
    }

    if (profile.phone) {
        let decrypted = await decrypt(profile.phone.value, key);
        if (decrypted) {
            profile.phone.value = decrypted;
        }
    }

    if (profile.photo) {
        let decrypted = await decrypt(profile.photo.value, key);
        if (decrypted) {
            profile.photo.value = decrypted;
        }
    }

    if (profile.occupation) {
        let decrypted = await decrypt(profile.occupation.value, key);
        if (decrypted) {
            profile.occupation.value = decrypted;
        }
    }

    if (profile.company) {
        let decrypted = await decrypt(profile.company.value, key);
        if (decrypted) {
            profile.company.value = decrypted;
        }
    }

    if (profile.address) {
        if (profile.address.value.country) {
            let decrypted = await decrypt(profile.address.value.country, key);
            if (decrypted) {
                profile.address.value.country = decrypted;
            }
        }
        if (profile.address.value.city) {
            let decrypted = await decrypt(profile.address.value.city, key);
            if (decrypted) {
                profile.address.value.city = decrypted;
            }
        }
        if (profile.address.value.street) {
            let decrypted = await decrypt(profile.address.value.street, key);
            if (decrypted) {
                profile.address.value.street = decrypted;
            }
        }
        if (profile.address.value.street_number) {
            let decrypted = await decrypt(profile.address.value.street_number, key);
            if (decrypted) {
                profile.address.value.street_number = decrypted;
            }
        }
    }
    return profile;
}


export async function decryptGdprProfileWithKey(profile: ApiGdprProfile, key: CryptoKey): Promise<ApiGdprProfile> {

    if (profile.name) {
        let decrypted = await decrypt(profile.name, key);
        if (decrypted) {
            profile.name = decrypted;
        }
    }

    if (profile.title) {
        let decrypted = await decrypt(profile.title, key);
        if (decrypted) {
            profile.title = decrypted;
        }
    }

    if (profile.surname) {
        let decrypted = await decrypt(profile.surname, key);
        if (decrypted) {
            profile.surname = decrypted;
        }
    }

    if (profile.email) {
        let decrypted = await decrypt(profile.email, key);
        if (decrypted) {
            profile.email = decrypted;
        }
    }

    if (profile.username) {
        let decrypted = await decrypt(profile.username, key);
        if (decrypted) {
            profile.username = decrypted;
        }
    }

    if (profile.date_of_birth) {
        let decrypted = await decrypt(profile.date_of_birth, key);
        if (decrypted) {
            profile.date_of_birth = decrypted;
        }
    }

    if (profile.gender) {
        let decrypted = await decrypt(profile.gender, key);
        if (decrypted) {
            profile.gender = decrypted;
        }
    }

    if (profile.phone) {
        let decrypted = await decrypt(profile.phone, key);
        if (decrypted) {
            profile.phone = decrypted;
        }
    }

    if (profile.photo) {
        let decrypted = await decrypt(profile.photo, key);
        if (decrypted) {
            profile.photo = decrypted;
        }
    }

    if (profile.occupation) {
        let decrypted = await decrypt(profile.occupation, key);
        if (decrypted) {
            profile.occupation = decrypted;
        }
    }

    if (profile.company) {
        let decrypted = await decrypt(profile.company, key);
        if (decrypted) {
            profile.company = decrypted;
        }
    }

    if (profile.address) {
        if (profile.address.country) {
            let decrypted = await decrypt(profile.address.country, key);
            if (decrypted) {
                profile.address.country = decrypted;
            }
        }
        if (profile.address.city) {
            let decrypted = await decrypt(profile.address.city, key);
            if (decrypted) {
                profile.address.city = decrypted;
            }
        }
        if (profile.address.street) {
            let decrypted = await decrypt(profile.address.street, key);
            if (decrypted) {
                profile.address.street = decrypted;
            }
        }
        if (profile.address.street_number) {
            let decrypted = await decrypt(profile.address.street_number, key);
            if (decrypted) {
                profile.address.street_number = decrypted;
            }
        }
    }
    return profile;
}

export async function decryptSharedProfileWithKey(profile: SharedProfileAPI, key: CryptoKey): Promise<SharedProfileAPI> {
    if (profile.name) {
        let decrypted = await decrypt(profile.name.value, key);
        if (decrypted) {
            profile.name.value = decrypted;
        }
    }

    if (profile.title) {
        let decrypted = await decrypt(profile.title.value, key);
        if (decrypted) {
            profile.title.value = decrypted;
        }
    }

    if (profile.surname) {
        let decrypted = await decrypt(profile.surname.value, key);
        if (decrypted) {
            profile.surname.value = decrypted;
        }
    }

    if (profile.email) {
        let decrypted = await decrypt(profile.email.value, key);
        if (decrypted) {
            profile.email.value = decrypted;
        }
    }

    if (profile.username) {
        let decrypted = await decrypt(profile.username.value, key);
        if (decrypted) {
            profile.username.value = decrypted;
        }
    }

    if (profile.date_of_birth) {
        let decrypted = await decrypt(profile.date_of_birth.value, key);
        if (decrypted) {
            profile.date_of_birth.value = decrypted;
        }
    }

    if (profile.gender) {
        let decrypted = await decrypt(profile.gender.value, key);
        if (decrypted) {
            profile.gender.value = decrypted;
        }
    }

    if (profile.phone) {
        let decrypted = await decrypt(profile.phone.value, key);
        if (decrypted) {
            profile.phone.value = decrypted;
        }
    }

    if (profile.photo) {
        let decrypted = await decrypt(profile.photo.value, key);
        if (decrypted) {
            profile.photo.value = decrypted;
        }
    }

    if (profile.occupation) {
        let decrypted = await decrypt(profile.occupation.value, key);
        if (decrypted) {
            profile.occupation.value = decrypted;
        }
    }

    if (profile.company) {
        let decrypted = await decrypt(profile.company.value, key);
        if (decrypted) {
            profile.company.value = decrypted;
        }
    }

    if (profile.address) {
        if (profile.address.value.country) {
            let decrypted = await decrypt(profile.address.value.country, key);
            if (decrypted) {
                profile.address.value.country = decrypted;
            }
        }
        if (profile.address.value.city) {
            let decrypted = await decrypt(profile.address.value.city, key);
            if (decrypted) {
                profile.address.value.city = decrypted;
            }
        }
        if (profile.address.value.street) {
            let decrypted = await decrypt(profile.address.value.street, key);
            if (decrypted) {
                profile.address.value.street = decrypted;
            }
        }
        if (profile.address.value.street_number) {
            let decrypted = await decrypt(profile.address.value.street_number, key);
            if (decrypted) {
                profile.address.value.street_number = decrypted;
            }
        }
    }
    return profile;
}

async function decryptKeyFromStorage(): Promise<CryptoKey | null> {
    let userKey = localStorage.getItem("userKey");
    let storedStretchedMasterKey = localStorage.getItem("stretchedMasterKey");
    if (storedStretchedMasterKey && userKey) {
        const stretchedMasterKey = Buffer.from(storedStretchedMasterKey, "hex");
        return await decryptSymmetricKey(stretchedMasterKey, userKey);
    }
    return null;
}

function getProfileCategory(category: string, other: string): string | { Other: string; } {
    return category === "My custom category" ? other : category;
}


export async function getScopeInformation(): Promise<ScopeIDs> {
    let storedScopes = localStorage.getItem("scopeIds");
    if (storedScopes === null) {
        let scopes = await getScopeIds();
        localStorage.setItem("scopeIds", JSON.stringify(scopes));
        return scopes;
    }
    return JSON.parse(storedScopes);
}


export async function encryptProfile(values: FormValues): Promise<UploadProfile | null> {
    let scopes = await getScopeInformation();
    let decryptedKey = await decryptKeyFromStorage();
    if (decryptedKey) {
        let profile: UploadProfile = {
            "category": getProfileCategory(values.category, values.categoryOther),
            "details": []
        };
        if (values.gender && values.gender.length > 0) {
            let encryptedGender = await encrypt(values.gender, decryptedKey);
            profile.details.push(
                { "id": scopes.gender, value: encryptedGender }
            );
        };

        if (values.name && values.name.length > 0) {
            let encryptedName = await encrypt(values.name, decryptedKey);
            profile.details.push(
                { "id": scopes.name, "value": encryptedName }
            );
        };

        if (values.username && values.username.length > 0) {
            let encryptedUsername = await encrypt(values.username, decryptedKey);
            profile.details.push(
                { "id": scopes.username, "value": encryptedUsername }
            );
        };

        if (values.email && values.email.length > 0) {
            let encryptedEmail = await encrypt(values.email, decryptedKey);
            profile.details.push(
                { "id": scopes.email, "value": encryptedEmail }
            )
        };

        if (values.surname && values.surname.length > 0) {
            let encryptedSurname = await encrypt(values.surname, decryptedKey);
            profile.details.push(
                { "id": scopes.surname, "value": encryptedSurname }
            )
        };

        if (values.title && values.title.length > 0) {
            let encryptedTitle = await encrypt(values.title, decryptedKey);
            profile.details.push(
                { "id": scopes.title, "value": encryptedTitle }
            )
        };

        if (values.dateOfBirth && values.dateOfBirth.length > 0) {
            let encryptedDateOfBirth = await encrypt(values.dateOfBirth.toString(), decryptedKey);
            profile.details.push(
                { "id": scopes.date_of_birth, "value": encryptedDateOfBirth }
            )
        };

        if (values.phone && values.phone.length > 0) {
            let encryptedPhone = await encrypt(values.phone, decryptedKey);
            profile.details.push(
                { "id": scopes.phone, "value": encryptedPhone }
            )
        };

        if (values.occupation && values.occupation.length > 0) {
            let encryptedOccupation = await encrypt(values.occupation, decryptedKey);
            profile.details.push(
                { "id": scopes.occupation, "value": encryptedOccupation }
            )
        };

        if (values.company && values.company.length > 0) {
            let encryptedCompany = await encrypt(values.company, decryptedKey);
            profile.details.push(
                { "id": scopes.company, "value": encryptedCompany }
            )
        };

        if (values.photo && values.photo.length > 0) {
            let encryptedPhoto = await encrypt(values.photo, decryptedKey);
            profile.details.push(
                { "id": scopes.photo, "value": encryptedPhoto }
            )
        };
        let address: {
            country: string | undefined;
            city: string | undefined;
            street: string | undefined;
            street_number: string | undefined;
        } = {
            country: undefined,
            city: undefined,
            street: undefined,
            street_number: undefined
        };
        if (values.addressCountry && values.addressCountry.length > 0) {
            let encryptedCountry = await encrypt(values.addressCountry, decryptedKey);
            address.country = encryptedCountry;
        }
        if (values.addressCity && values.addressCity.length > 0) {
            let encryptedCity = await encrypt(values.addressCity, decryptedKey);
            address.city = encryptedCity;
        }
        if (values.addressStreet && values.addressStreet.length > 0) {
            let encryptedStreet = await encrypt(values.addressStreet, decryptedKey);
            address.street = encryptedStreet;
        }

        if (values.addressNumber && values.addressNumber.length > 0) {
            let encryptedNumber = await encrypt(values.addressNumber, decryptedKey);
            address.street_number = encryptedNumber;
        }

        if (address.country ||
            address.city ||
            address.street ||
            address.street_number
        ) {
            profile.details.push(
                { "id": scopes.address, "value": JSON.stringify(address) }
            )
        }
        return profile;
    }
    return null;
}

export async function encryptRandomProfile(values: RandomProfile): Promise<UploadProfile | null> {
    let scopes = await getScopeInformation();
    let decryptedKey = await decryptKeyFromStorage();
    if (decryptedKey) {
        let profile: UploadProfile = {
            "category": "Random",
            "details": []
        };

        if (values.gender && values.gender.length > 0) {
            let encryptedGender = await encrypt(values.gender, decryptedKey);
            profile.details.push(
                { "id": scopes.gender, value: encryptedGender }
            );
        };

        if (values.name && values.name.first.length > 0) {
            let encryptedName = await encrypt(values.name.first, decryptedKey);
            profile.details.push(
                { "id": scopes.name, "value": encryptedName }
            );
        };

        if (values.login && values.login.username.length > 0) {
            let encryptedUsername = await encrypt(values.login.username, decryptedKey);
            profile.details.push(
                { "id": scopes.username, "value": encryptedUsername }
            );
        };

        if (values.name && values.name.last.length > 0) {
            let encryptedSurname = await encrypt(values.name.last, decryptedKey);
            profile.details.push(
                { "id": scopes.surname, "value": encryptedSurname }
            )
        };

        if (values.name && values.name.title.length > 0) {
            let encryptedTitle = await encrypt(values.name.title, decryptedKey);
            profile.details.push(
                { "id": scopes.title, "value": encryptedTitle }
            )
        };

        if (values.dob) {
            let encryptedDateOfBirth = await encrypt(values.dob.date, decryptedKey);
            profile.details.push(
                { "id": scopes.date_of_birth, "value": encryptedDateOfBirth }
            )
        };

        if (values.phone && values.phone.length > 0) {
            let encryptedPhone = await encrypt(values.phone, decryptedKey);
            profile.details.push(
                { "id": scopes.phone, "value": encryptedPhone }
            )
        };

        if (values.occupation) {
            let encryptedOccupation = await encrypt(values.occupation, decryptedKey);
            profile.details.push(
                { "id": scopes.occupation, "value": encryptedOccupation }
            )
        };

        if (values.company) {
            let encryptedCompany = await encrypt(values.company, decryptedKey);
            profile.details.push(
                { "id": scopes.company, "value": encryptedCompany }
            )
        };

        if (values.picture) {
            let encryptedPhoto = await encrypt(values.picture.thumbnail, decryptedKey);
            profile.details.push(
                { "id": scopes.photo, "value": encryptedPhoto }
            )
        };
        if (values.location) {
            let address: {
                country: string | undefined;
                city: string | undefined;
                street: string | undefined;
                street_number: string | undefined;
            } = {
                country: undefined,
                city: undefined,
                street: undefined,
                street_number: undefined
            };
            if (values.location.country) {
                let encryptedCountry = await encrypt(values.location.country, decryptedKey);
                address.country = encryptedCountry;
            }
            if (values.location.city) {
                let encryptedCity = await encrypt(values.location.city, decryptedKey);
                address.city = encryptedCity;
            }
            if (values.location.street.name) {
                let encryptedStreet = await encrypt(values.location.street.name, decryptedKey);
                address.street = encryptedStreet;
            }

            if (values.location.street.number) {
                let encryptedNumber = await encrypt(values.location.street.number.toString(), decryptedKey);
                address.street_number = encryptedNumber;
            }

            if (address.country ||
                address.city ||
                address.street ||
                address.street_number
            ) {
                profile.details.push(
                    { "id": scopes.address, "value": JSON.stringify(address) }
                )
            }
        }

        return profile;
    }
    return null;
}

function str2ab(str: string) {
  const buf = new ArrayBuffer(str.length);
  const bufView = new Uint8Array(buf);
  for (let i = 0, strLen = str.length; i < strLen; i++) {
    bufView[i] = str.charCodeAt(i);
  }
  return buf;
}


export async function encryptConsent(
    rpId: string,
    clientKey: string,
    selectedProfile: ApiProfile, 
    scopes: ClientClaims,
    selectedClaims: Set<string>,
): Promise<newConsent> {
   
    let decryptedKey = await decryptKeyFromStorage();
    let toSend: newConsent = {
        rp_id: rpId,
        profile_id: selectedProfile.id,
    };
    const pemHeader = "-----BEGIN PUBLIC KEY-----";
    const pemFooter = "-----END PUBLIC KEY-----";
    const pemContents = clientKey.substring(
        pemHeader.length,
        clientKey.length - pemFooter.length,
    );
    const binaryDerString = window.atob(pemContents);
    const binaryDer = str2ab(binaryDerString);
    const key = await window.crypto.subtle.importKey(
        "spki",
        binaryDer,
        {
            name: "RSA-OAEP",
            hash: "SHA-256",
        },
        false,
        ["wrapKey"],
    );
    console.log("key", key);
    let aeskey = await createSymmetricKey();
    let encryptedAeskey = await window.crypto.subtle.wrapKey("raw", aeskey, key, { name: 'RSA-OAEP' });
    const toAddKey = Buffer.from(encryptedAeskey).toString("base64");
    let selectedScopes = [];
    if (selectedProfile && decryptedKey) {
        if (scopes.name && (!scopes.name.optional || selectedClaims.has("name")) && selectedProfile.name) {

            selectedScopes.push({
                scope_type_id: scopes.name.id,
                scope_type: "name",
                value: await encrypt(selectedProfile.name.value, aeskey),
                original_value: await encrypt(selectedProfile.name.value, decryptedKey)
            });
        }
        if (scopes.photo && (!scopes.photo.optional || selectedClaims.has("photo")) && selectedProfile.photo) {
            selectedScopes.push({
                scope_type_id: scopes.photo.id,
                scope_type: "photo",
                value: await encrypt(selectedProfile.photo.value, aeskey),
                original_value: await encrypt(selectedProfile.photo.value, decryptedKey)
            });
        }
        if (scopes.email && (!scopes.email.optional || selectedClaims.has("email")) && selectedProfile.email) {
            selectedScopes.push({
                scope_type_id: scopes.email.id,
                scope_type: "email",
                value: await encrypt(selectedProfile.email.value, aeskey),
                original_value: await encrypt(selectedProfile.email.value, decryptedKey)
            });
        }
        if (scopes.phone && (!scopes.phone.optional || selectedClaims.has("phone")) && selectedProfile.phone) {
            selectedScopes.push({
                scope_type_id: scopes.phone.id,
                scope_type: "phone",
                value: await encrypt(selectedProfile.phone.value, aeskey),
                original_value: await encrypt(selectedProfile.phone.value, decryptedKey)
            });
        }
        if (scopes.title && (!scopes.title.optional || selectedClaims.has("title")) && selectedProfile.title) {
            selectedScopes.push({
                scope_type_id: scopes.title.id,
                scope_type: "title",
                value: await encrypt(selectedProfile.title.value, aeskey),
                original_value: await encrypt(selectedProfile.title.value, decryptedKey)
            });
        }
        if (scopes.username && (!scopes.username.optional || selectedClaims.has("username")) && selectedProfile.username) {
            selectedScopes.push({
                scope_type_id: scopes.username.id,
                scope_type: "username",
                value: await encrypt(selectedProfile.username.value, aeskey),
                original_value: await encrypt(selectedProfile.username.value, decryptedKey)
            });
        }
        if (scopes.occupation && (!scopes.occupation.optional || selectedClaims.has("occupation")) && selectedProfile.occupation) {
            selectedScopes.push({
                scope_type_id: scopes.occupation.id,
                scope_type: "occupation",
                value: await encrypt(selectedProfile.occupation.value, aeskey),
                original_value: await encrypt(selectedProfile.occupation.value, decryptedKey)
            });
        }
        if (scopes.company && (!scopes.company.optional || selectedClaims.has("company")) && selectedProfile.company) {
            selectedScopes.push({
                scope_type_id: scopes.company.id,
                scope_type: "company",
                value: await encrypt(selectedProfile.company.value, aeskey),
                original_value: await encrypt(selectedProfile.company.value, decryptedKey)
            });
        }
        if (scopes.surname && (!scopes.surname.optional || selectedClaims.has("surname")) && selectedProfile.surname) {
            selectedScopes.push({
                scope_type_id: scopes.surname.id,
                scope_type: "surname",
                value: await encrypt(selectedProfile.surname.value, aeskey),
                original_value: await encrypt(selectedProfile.surname.value, decryptedKey)
            });
        }
        if (scopes.date_of_birth && (!scopes.date_of_birth.optional || selectedClaims.has("date of birth")) && selectedProfile.date_of_birth) {
            selectedScopes.push({
                scope_type_id: scopes.date_of_birth.id,
                scope_type: "date_of_birth",
                value: await encrypt(selectedProfile.date_of_birth.value, aeskey),
                original_value: await encrypt(selectedProfile.date_of_birth.value, decryptedKey)
            });
        }
        if (scopes.address && (!scopes.address.optional ||
            selectedClaims.has("address_country") ||
            selectedClaims.has("address_city") ||
            selectedClaims.has("address_street") ||
            selectedClaims.has("address_number")
        ) && selectedProfile.address) {
            let originalAddress: {
                country: string | undefined;
                city: string | undefined;
                street: string | undefined;
                street_number: string | undefined;
            } = {
                country: undefined,
                city: undefined,
                street: undefined,
                street_number: undefined
            };
            let address: {
                country: string | undefined;
                city: string | undefined;
                street: string | undefined;
                street_number: string | undefined;
            } = {
                country: undefined,
                city: undefined,
                street: undefined,
                street_number: undefined
            };
            if (selectedClaims.has("address_country") && selectedProfile.address.value.country) {
                let encryptedCountry = await encrypt(selectedProfile.address.value.country, aeskey);
                address.country = encryptedCountry;
                originalAddress.country = await encrypt(selectedProfile.address.value.country, decryptedKey);
            }
            if (selectedClaims.has("address_city") && selectedProfile.address.value.city) {
                let encryptedCity = await encrypt(selectedProfile.address.value.city, aeskey);
                address.city = encryptedCity;
                originalAddress.city = await encrypt(selectedProfile.address.value.city, decryptedKey);
            }
            if (selectedClaims.has("address_street") && selectedProfile.address.value.street) {
                let encryptedStreet = await encrypt(selectedProfile.address.value.street, aeskey);
                address.street = encryptedStreet;
                originalAddress.street = await encrypt(selectedProfile.address.value.street, decryptedKey);
            }

            if (selectedClaims.has("address_number") && selectedProfile.address.value.street_number) {
                let encryptedNumber = await encrypt(selectedProfile.address.value.street_number, aeskey);
                address.street_number = encryptedNumber;
                originalAddress.street_number = await encrypt(selectedProfile.address.value.street_number, decryptedKey);
            }

            if (address.country ||
                address.city ||
                address.street ||
                address.street_number
            ) {
                selectedScopes.push({
                    scope_type_id: scopes.address.id,
                    scope_type: "address",
                    value: JSON.stringify(address),
                    original_value: JSON.stringify(originalAddress)
                });
            }
        }
    }
    (toSend as newConsent).scopes = selectedScopes;
    (toSend as newConsent).key = toAddKey;
    return toSend;
}
