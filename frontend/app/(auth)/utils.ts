import wretch from "wretch";
import { ApiGdprProfile, ApiProfile, UploadProfile } from "@/app/components/profiles/types";
import { DashboardUser, ClientInfo } from "@/app/components/dashboard/types";
import { ResourceNotFoundError, ServerError, UnauthorisedError } from "@/app/components/errorTypes";
import { ApiGdprConsent, ConsentAPI, ConsentDetailAPI } from "../components/consent/types";

export interface GdprData {
  profiles: ApiGdprProfile[],
  consents: ApiGdprConsent[]

}

export interface ClaimStructure {
  id: number,
  purpose: string,
  optional: boolean
}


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
  open_id: number,
  auth_time: number,
}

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


export interface Client {
  scopes: ClientClaims,
  rp: {
    id: string,
    name: string,
    logo: string,
    key: string
  }
}


export interface LoginAttempt {
  date: string,
  user_agent: string,
}

interface SessionDuration {
  duration: number;
}

export interface LoginHistory {
  on: boolean,
  history?: LoginAttempt[]
}

const api = wretch(`${process.env.NEXT_PUBLIC_HTTP_ADDRESS}`)
  .accept("application/json")
  .options({ "credentials": "include" })
  ;


const register = (email: string, username: string, password: string) => {
  return api.post({ email, username, password }, "/api/register/");
};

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

export async function apiLogout() {
  api.get("/api/logout");
};


const profileCategories = () => {
  return api.get("/api/config/profile_categories");
};


export async function getDashboard(): Promise<any> {
  return api.get("/api/dashboard")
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

export async function getUser(): Promise<DashboardUser> {
  return api.get("/api/whoami")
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
export async function getProfile(id: string): Promise<ApiProfile> {
  return api.get(`/api/profile/${id}`).json();
};

export async function getMyProfiles(): Promise<ApiProfile[]> {
  return api.get(`/api/profiles/`).json();
};

export async function getProfileCompanies(id: string): Promise<ApiProfile[]> {
  return api.get(`/api/profile/companies/${id}`).json();
};

export async function getScopes(id: string, scope: string): Promise<ApiProfile> {
  return api.post({ scopes: scope }, `/api/client/${id}/scopes`).json();
};

export async function getClient(id: string, scope: string): Promise<Client> {
  return api.post({ scopes: scope }, `/api/client/${id}`)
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

export async function getOauthRedirect(searchParams: string): Promise<{ redirect_uri: string, data?: { code: string, iss: string, nonce?: string } }> {
  return api.get(`/oauth/redirect?${searchParams}`).json();

};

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

export async function getCodes(): Promise<string[]> {
  return api.get('/api/user/otp/codes')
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

export async function logout() {
  await apiLogout();
  cookieStore.delete("id");
  sessionStorage.clear();
  localStorage.clear();
}

export function logoutFrontend() {
  cookieStore.delete("id");
  sessionStorage.clear();
  localStorage.clear();
}

export async function cancelConsent(searchParams: string): Promise<{ redirect_uri: string }> {
  return api.get(`/oauth/redirect/cancel?${searchParams}`).json();
};

export async function createNewProfile(profile: UploadProfile): Promise<string> {
  return api.post(profile, "/api/profile/").json();
}

export async function updateProfile(id: string, profile: UploadProfile): Promise<any> {
  return api.put(profile, `/api/profile/${id}`).json();
}

export async function deleteProfile(id: string): Promise<any> {
  return api.delete(`/api/profile/${id}`);
}

export async function revokeConsent(id: string): Promise<any> {
  return api.delete(`/api/consent/${id}`);
}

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


export async function newConsent(data: any): Promise<string> {
  return api.post(data, `/api/consent/`).json()
}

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

export async function updateConsent(id: string, claimToDelete: number[], addressClaims: string[]): Promise<any> {
  return api
  .json({ ids: claimToDelete, address_claims: addressClaims})
  .url(`/api/consent/shared/${id}`).patch().json();
}

export async function updateExpiration(id: string, expiration_date: string | null): Promise<any> {
  return api
  .json({ new_date: expiration_date })
  .url(`/api/consent/expiration/${id}`).patch().json();
}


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


export async function getLoginHistory(): Promise<LoginHistory> {
  return api.get(`/api/user/settings/login`)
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

export async function setLoginHistory(on: boolean): Promise<any> {
  return api.patch({ on }, `/api/user/settings/login`);
}


export async function updateSessionDuration(sessionDur: number): Promise<any> {
  return api.patch({ duration: sessionDur }, `/api/user/settings/session`);
}

export async function getSessionDuration(): Promise<SessionDuration> {
  return api.get(`/api/user/settings/session`).json();
}

export async function updateUser(values: { username?: string, name?: string, photo?: string }): Promise<any> {
  return api.patch(values, `/api/user/`);
}

export async function updateCredentials(email: string, masterPasswordHash: string, protectedKey: string): Promise<any> {
  return api.put({ email, master_password_hash: masterPasswordHash, protected_symmetric_key: protectedKey }, `/api/user/auth`);
}

export async function getScopeIds(): Promise<ScopeIDs> {
  return api.get(`/api/config/scopes`).json();
}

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
    register,
    logout,
    profileCategories,
  };
};