import wretch from "wretch";
import { ApiGdprProfile, ApiProfile, UploadProfile } from "@/app/components/profiles/types";
import { DashboardUser, ClientInfo } from "@/app/components/dashboard/types";
import { ConflictError, ResourceNotFoundError, ServerError, UnauthorisedError } from "@/app/components/errorTypes";
import { ApiGdprConsent, ConsentAPI, ConsentDetailAPI } from "../components/consent/types";

/**
 * GDPR data type
 */
export interface GdprData {
  profiles: ApiGdprProfile[],
  consents: ApiGdprConsent[]

}

/**
 * Claim structure type
 */
export interface ClaimStructure {
  id: number,
  purpose: string,
  optional: boolean
}

/**
 * Scope IDs type
 */
export interface ScopeIDs {
  photo: number,
  title: number,
  gender: number,
  name: number,
  surname: number,
  occupation: number,
  date_of_birth: number,
  company: number,
  username: number,
  email: number,
  address: number,
  phone: number,
  openid: number,
  auth_time: number,
}

/**
 * Client claims
 */
export interface ClientClaims {
  name: ClaimStructure,
  photo: ClaimStructure,
  gender: ClaimStructure,
  occupation: ClaimStructure,
  phone: ClaimStructure,
  company: ClaimStructure,
  surname: ClaimStructure,
  email: ClaimStructure,
  username: ClaimStructure,
  date_of_birth: ClaimStructure,
  address: ClaimStructure,
  title: ClaimStructure,
}

/**
 * Client type
 */
export interface Client {
  scopes: ClientClaims,
  rp: {
    id: string,
    name: string,
    logo: string,
    key: string
  }
}

/**
 * Login history data type
 */
export interface LoginAttempt {
  date: string,
  user_agent: string,
}

/**
 * Login history type
 */
export interface LoginHistory {
  on: boolean,
  history?: LoginAttempt[]
}

/**
 * Wretch instance to request data from the backend 
 */
const api = wretch(`${process.env.NEXT_PUBLIC_HTTP_ADDRESS}`)
  .accept("application/json")
  // allow backend origin
  .headers({"Access-Control-Allow-Origin": "http://127.0.0.1:8000"})
  // include cookies
  .options({ "credentials": "include" });

/**
 * Registeres user
 * @param email: user email
 * @param master_password_hash: master key hash
 * @param protected_symmetric_key: encrypted symmetric key
 * return Conflict error is status code is 409
 */
export async function registerUser(email: string, master_password_hash: string, protected_symmetric_key: string) {
  return api.post({ email: email, master_password_hash: master_password_hash, protected_symmetric_key: protected_symmetric_key }, "/api/register")
    .error(409, (err) => {throw new ConflictError});
};

/**
 * Login the user
 * @param email: user email
 * @param master_password_hash: master key hash
 * @param token: token from email during registration, optional
 */
const login = (email: string, master_password_hash: string, token?: string | null | undefined) => {
  return api.post({ email: email, master_password_hash: master_password_hash, id_token: token }, "/api/login")
    .unauthorized((err) => {
      throw new UnauthorisedError(err.message);
    })
    .notFound((err) => {
      throw new ResourceNotFoundError(err.message);
    })
    .badRequest((err) => {
      throw new ServerError(err.message);
    })
    .internalError((err) => {
      throw new ServerError(err.message);
    });
};

/**
 * Logout the user from the backend
 */
export async function apiLogout() {
  api.get("/api/logout");
};

/**
 * Gets the current user
 */
export async function getUser(): Promise<DashboardUser> {
  return api.get("/api/user/")
    .unauthorized((err) => {
      throw new UnauthorisedError(err.message);
    })
    .notFound((err) => {
      throw new ResourceNotFoundError(err.message);
    })
    .badRequest((err) => {
      throw new ServerError(err.message);
    })
    .internalError((err) => {
      throw new ServerError(err.message);
    })
    .json();
};

/**
 * Gets the specific profile
 * @param id: profile ID
 * @returns returns ApiProfile data
 */
export async function getProfile(id: string): Promise<ApiProfile> {
  return api.get(`/api/profile/${id}`).json();
};

/**
 * Gets all the profiles for the user
 * @returns returns a list of ApiProfile data
 */
export async function getMyProfiles(): Promise<ApiProfile[]> {
  return api.get(`/api/profiles/`).json();
};

/**
 * Check the RP's scope
 * @param id: RP ID
 * @param scope: white space separated list of requested scope
 * @returns returns client information with filtered scope
 */
export async function getClient(id: string, scope: string): Promise<Client> {
  return api.post({ scopes: scope }, `/api/client/scopes/${id}`)
    .unauthorized((err) => {
      throw new UnauthorisedError(err.message);
    })
    .notFound((err) => {
      throw new ResourceNotFoundError(err.message);
    })
    .badRequest((err) => {
      throw new ServerError(err.message);
    })
    .internalError((err) => {
      throw new ServerError(err.message);
    })
    .json()
};

/**
 * Gets basic information about RP
 * @param id: RP ID
 * @returns returns client information
 */
export async function getClientBasic(id: string): Promise<ClientInfo> {
  return api.get(`/api/client/${id}`)
    .notFound((err) => {
      throw new ResourceNotFoundError(err.message);
    })
    .badRequest((err) => {
      throw new ServerError(err.message);
    })
    .internalError((err) => {
      throw new ServerError(err.message);
    }).json();
};


/**
 * Disbales 2FA (OTP)
 */
export async function disableOtp() {
  return api.get('/api/user/otp/disable')
    .notFound((err) => {
      throw new ResourceNotFoundError(err.message);
    })
    .badRequest((err) => {
      throw new ServerError(err.message);
    })
    .internalError((err) => {
      throw new ServerError(err.message);
    })
}

/**
 * Checks if 2FA (OTP) is enabled
 * @returns on - indicator if OTP is enabled
 */
export async function enabledOtp(): Promise<{ on: boolean }> {
  return api.get('/api/user/otp/enabled')
    .notFound((err) => {
      throw new ResourceNotFoundError(err.message);
    })
    .badRequest((err) => {
      throw new ServerError(err.message);
    })
    .internalError((err) => {
      throw new ServerError(err.message);
    })
    .json()
}

/**
 * Requests all data: profiles and consents
 * @returns data about profiles and consents
 */
export async function requesAlltData(): Promise<GdprData> {
  return api.get(`/api/user/gdpr/all`)
    .notFound((err) => {
      throw new ResourceNotFoundError(err.message);
    })
    .badRequest((err) => {
      throw new ServerError(err.message);
    })
    .internalError((err) => {
      throw new ServerError(err.message);
    })
    .json()
}

/**
 * Requests all data about profiles
 * @returns data about profiles
 */
export async function requestProfiles(): Promise<ApiGdprProfile[]> {
  return api.get(`/api/user/gdpr/profiles`)
    .notFound((err) => {
      throw new ResourceNotFoundError(err.message);
    })
    .badRequest((err) => {
      throw new ServerError(err.message);
    })
    .internalError((err) => {
      throw new ServerError(err.message);
    })
    .json()
}

/**
 * Requests all data about consents
 * @returns data about consents
 */
export async function requestConsents(): Promise<ApiGdprConsent[]> {
  return api.get(`/api/user/gdpr/consents`)
    .notFound((err) => {
      throw new ResourceNotFoundError(err.message);
    })
    .badRequest((err) => {
      throw new ServerError(err.message);
    })
    .internalError((err) => {
      throw new ServerError(err.message);
    })
    .json()
}

/**
 * Requests to generate an OTP
 * @returns OTP secret and URL for the QR code
 */
export async function generateOtp(): Promise<{ secret: string, url: string }> {
  return api.get('/api/user/otp/generate')
    .notFound((err) => {
      throw new ResourceNotFoundError(err.message);
    })
    .badRequest((err) => {
      throw new ServerError(err.message);
    })
    .internalError((err) => {
      throw new ServerError(err.message);
    }).json();
}

/**
 * Verifies OTP (initial set-up)
 * @param code: code from authenticator app
 */
export async function verifyOtp(code: string): Promise<string[]> {
  return api.post({ token: code }, '/api/user/otp/verify')
    .notFound((err) => {
      throw new ResourceNotFoundError(err.message);
    })
    .badRequest((err) => {
      throw new ServerError(err.message);
    })
    .internalError((err) => {
      throw new ServerError(err.message);
    })
    .json();
}

/**
 * Validates OTP code
 * @param code: code from authenticator app
 * @returns status of the validation
 */
export async function validateOtp(code: string): Promise<string> {
  return api.post({ token: code }, '/api/user/otp/validate')
    .notFound((err) => {
      throw new ResourceNotFoundError(err.message);
    })
    .badRequest((err) => {
      throw new ServerError(err.message);
    })
    .internalError((err) => {
      throw new ServerError(err.message);
    })
    .json();
}

/**
 * Validates recovery codes assosiated with 2FA
 * @param code: recovery code
 * @returns status of the validation
 */
export async function validateOtpCode(code: string): Promise<string> {
  return api.post({ token: code }, '/api/user/otp/forgot')
    .notFound((err) => {
      throw new ResourceNotFoundError(err.message);
    })
    .badRequest((err) => {
      throw new ServerError(err.message);
    })
    .internalError((err) => {
      throw new ServerError(err.message);
    })
    .json();
}

/**
 * Logs out the user
 * Sends logout request to backend
 * Cleans local Storage
 * Cleans cookie Store
 * Cleans session Storage
 */
export async function logout() {
  await apiLogout();
  cookieStore.delete("id");
  sessionStorage.clear();
  localStorage.clear();
}

/**
 * Logs out the user from frontend only
 * Cleans local Storage
 * Cleans cookie Store
 * Cleans session Storage
 */
export function logoutFrontend() {
  cookieStore.delete("id");
  sessionStorage.clear();
  localStorage.clear();
}

/**
 * Cancels the consent
 * @param searchParams: current query parameters in URL
 * @returns redirect URL
 */
export async function cancelConsent(searchParams: string): Promise<{ redirect_uri: string }> {
  return api.get(`/oauth/redirect/cancel?${searchParams}`).json();
};

/**
 * Create new profile
 * @param profile: new profile
 * @returns status
 */
export async function createNewProfile(profile: UploadProfile): Promise<string> {
  return api.post(profile, "/api/profile/").json();
}

/**
 * Updates existing profile
 * @param id: profile ID
 * @param profile: updated profile
 */
export async function updateProfile(id: string, profile: UploadProfile): Promise<any> {
  return api.put(profile, `/api/profile/${id}`).json();
}

/**
 * Delete profile
 * @param id: profile ID
 */
export async function deleteProfile(id: string): Promise<any> {
  return api.delete(`/api/profile/${id}`);
}

/**
 * Revoke consent
 * @param id: consent ID
 * @returns status
 */
export async function revokeConsent(id: string): Promise<any> {
  return api.delete(`/api/consent/${id}`);
}

/**
 * Gets specific consent
 * @param id: consent ID
 * @returns consent details
 */
export async function getConsent(id: string): Promise<ConsentDetailAPI> {
  return api.get(`/api/consent/${id}`)
    .unauthorized((err) => {
      throw new UnauthorisedError(err.message);
    })
    .notFound((err) => {
      throw new ResourceNotFoundError(err.message);
    })
    .badRequest((err) => {
      throw new ServerError(err.message);
    })
    .internalError((err) => {
      throw new ServerError(err.message);
    })
    .json();
}


/**
 * Creates new consent
 * @param data: consent data
 * @returns status
 */
export async function newConsent(data: any): Promise<string> {
  return api.post(data, `/api/consent/`).json()
}

/**
 * Purges all profiles
 */
export async function purgeProfiles(): Promise<any> {
  return api.delete(`/api/profiles/`)
    .unauthorized((err) => {
      throw new UnauthorisedError(err.message);
    })
    .notFound((err) => {
      throw new ResourceNotFoundError(err.message);
    })
    .badRequest((err) => {
      throw new ServerError(err.message);
    })
    .internalError((err) => {
      throw new ServerError(err.message);
    });
}

/**
 * Purges all consents
 */
export async function purgeConsents(): Promise<any> {
  return api.delete(`/api/consents/`)
    .unauthorized((err) => {
      throw new UnauthorisedError(err.message);
    })
    .notFound((err) => {
      throw new ResourceNotFoundError(err.message);
    })
    .badRequest((err) => {
      throw new ServerError(err.message);
    })
    .internalError((err) => {
      throw new ServerError(err.message);
    });
}

/**
 * Gets all the consents assosicated with the user
 * @returns list of consent data
 */
export async function getConsents(): Promise<ConsentAPI[]> {
  return api.get(`/api/consents/`)
    .unauthorized((err) => {
      throw new UnauthorisedError(err.message);
    })
    .notFound((err) => {
      throw new ResourceNotFoundError(err.message);
    })
    .badRequest((err) => {
      throw new ServerError(err.message);
    })
    .internalError((err) => {
      throw new ServerError(err.message);
    })
    .json();
}

/**
 * Deletes user's account
 */
export async function deleteAccount(): Promise<any> {
  return api.delete(`/api/user/`)
    .unauthorized((err) => {
      throw new UnauthorisedError(err.message);
    })
    .notFound((err) => {
      throw new ResourceNotFoundError(err.message);
    })
    .badRequest((err) => {
      throw new ServerError(err.message);
    })
    .internalError((err) => {
      throw new ServerError(err.message);
    });
}

/**
 * Updates consent
 * @param id: consent ID
 * @param claimToDelete: claim IDs to delete from cosnent (from shared data)
 * @param addressClaims: address claims to delete. One of the: country, city, street or street number 
 */
export async function updateConsent(id: string, claimToDelete: number[], addressClaims: string[]): Promise<any> {
  return api
  .json({ ids: claimToDelete, address_claims: addressClaims})
  .url(`/api/consent/shared/${id}`).patch().json();
}

/**
 * Updates consent expiration date
 * @param id: consent ID
 * @param expiration_date: new expiration date
 */
export async function updateExpiration(id: string, expiration_date: string | null): Promise<any> {
  return api
  .json({ new_date: expiration_date })
  .url(`/api/consent/expiration/${id}`).patch().json();
}


/**
 * Gets all the data that was shared
 * @param id: consent ID
 * @returns shared claims
 */
export async function getSharedClaims(id: string): Promise<any> {
  return api.get(`/api/consent/shared/${id}`)
    .unauthorized((err) => {
      throw new UnauthorisedError(err.message);
    })
    .notFound((err) => {
      throw new ResourceNotFoundError(err.message);
    })
    .badRequest((err) => {
      throw new ServerError(err.message);
    })
    .internalError((err) => {
      throw new ServerError(err.message);
    }).json();
}


/**
 * Gets login history
 * @returns login history
 */
export async function getLoginHistory(): Promise<LoginHistory> {
  return api.get(`/api/user/auth/login`)
    .unauthorized((err) => {
      throw new UnauthorisedError(err.message);
    })
    .notFound((err) => {
      throw new ResourceNotFoundError(err.message);
    })
    .badRequest((err) => {
      throw new ServerError(err.message);
    })
    .internalError((err) => {
      throw new ServerError(err.message);
    }).json();
}

/**
 * Changes login history settings
 * @param on: boolean if login history should be on
 * @returns status
 */
export async function setLoginHistory(on: boolean): Promise<any> {
  return api.patch({ on }, `/api/user/settings/login`);
}

/**
 * Updates user's data
 * @param username: new username
 * @param name: new name
 * @param photo: new photo as base64 string
 * @returns status
 */
export async function updateUser(values: { username?: string, name?: string, photo?: string }): Promise<any> {
  return api.patch(values, `/api/user/`);
}

/**
 * Updates user's credentials
 * @param email: email
 * @param masterPasswordHash: master key hash
 * @param protectedKey: encrypted symmetric key
 * @returns status
 */
export async function updateCredentials(email: string, masterPasswordHash: string, protectedKey: string): Promise<any> {
  return api.put({ email, master_password_hash: masterPasswordHash, protected_symmetric_key: protectedKey }, `/api/user/auth`);
}

/**
 * Gets current scope IDs
 * @returns returns object with scopes and their ids
 */
export async function getScopeIds(): Promise<ScopeIDs> {
  return api.get(`/api/config/scopes`).json();
}

/**
 * Logins RP
 * @param email: email
 * @param code: code from the email
 * @returns status
 */
export async function loginClient(email: string, code: string): Promise<string> {
  return api.post({ email, code }, '/api/business/login/code')
    .unauthorized((err) => {
      throw new UnauthorisedError(err.message);
    })
    .notFound((err) => {
      throw new ResourceNotFoundError(err.message);
    })
    .badRequest((err) => {
      throw new ServerError(err.message);
    })
    .internalError((err) => {
      throw new ServerError(err.message);
    }).json()
}

/**
 * Sends the request to backend to send email with the code
 * @param email: email
 * @returns status
 */
export async function sendClientEmail(email: string): Promise<string> {
  return api.post({ email }, '/api/business/login')
    .unauthorized((err) => {
      throw new UnauthorisedError(err.message);
    })
    .notFound((err) => {
      throw new ResourceNotFoundError(err.message);
    })
    .badRequest((err) => {
      throw new ServerError(err.message);
    })
    .internalError((err) => {
      throw new ServerError(err.message);
    }).json()
}


export const AuthActions = () => {
  return {
    login,
    logout
  };
};