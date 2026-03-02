import wretch, { WretchResponse } from "wretch";
import {ResourceNotFoundError, ServerError, UnauthorisedError, ConflictError} from "@/app/components/errorTypes";
import { Client, ClientCredentials } from "./types";


const api = wretch(`${process.env.NEXT_PUBLIC_HTTP_ADDRESS}/api/business`)
  .accept("application/json")
  .options({ "credentials": "include" })
;

export async function getClientData(): Promise<Client> {
    return api.get('/whoami')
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

export async function getMyScopes(): Promise<{ scope_type: string; purpose: string; optional: boolean; key: number }[]> {
    return api.get('/scopes')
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


export function getMyRedirectUrls(): Promise<string[]> {
    return api.get('/redirects')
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

export function register(email: string, name: string, logo: string): Promise<string> {
    return api.post({contact_email: email, name, logo}, '/register')
        .notFound((err) => {
          throw new ResourceNotFoundError(err.message);
        })
        .badRequest((err) => {
          throw new ServerError(err.message);
        })
        .error(409, error => { 
            throw new ConflictError()
         })
        .internalError((err) => {
          throw new ServerError(err.message);
        }).json()
}

export function completeRegistration(email: String, code: String ): Promise<string> {
    return api.post({email, code}, '/register/complete')
        .notFound((err) => {
          throw new ResourceNotFoundError(err.message);
        })
        .badRequest((err) => {
          throw new ServerError(err.message);
        })
        .error(409, error => { 
            throw new ConflictError()
         })
        .internalError((err) => {
          throw new ServerError(err.message);
        }).json()
}

export function updateAuthorisation(method: String, key: String, redirects: string[]): Promise<string> {
    return api.patch({auth_method: method, key, redirects: redirects}, '/settings/auth')
        .notFound((err) => {
          throw new ResourceNotFoundError(err.message);
        })
        .badRequest((err) => {
          throw new ServerError(err.message);
        })
        .error(409, error => { 
            throw new ConflictError()
         })
        .internalError((err) => {
          throw new ServerError(err.message);
        }).json()
}


export function getAuthorisation(): Promise<ClientCredentials> {
    return api.get('/settings/auth')
        .notFound((err) => {
          throw new ResourceNotFoundError(err.message);
        })
        .badRequest((err) => {
          throw new ServerError(err.message);
        })
        .error(409, error => { 
            throw new ConflictError()
         })
        .internalError((err) => {
          throw new ServerError(err.message);
        }).json()
}


export function getDomainFile(): Promise<WretchResponse> {
    return api.get('/files/domain')
        .notFound((err) => {
          throw new ResourceNotFoundError(err.message);
        })
        .badRequest((err) => {
          throw new ServerError(err.message);
        })
        .error(409, error => { 
            throw new ConflictError()
         })
        .internalError((err) => {
          throw new ServerError(err.message);
        }).res()
}

export function getFeaturesFile(): Promise<WretchResponse> {
    return api.get('/files/features')
        .notFound((err) => {
          throw new ResourceNotFoundError(err.message);
        })
        .badRequest((err) => {
          throw new ServerError(err.message);
        })
        .error(409, error => { 
            throw new ConflictError()
         })
        .internalError((err) => {
          throw new ServerError(err.message);
        }).res()
}

export function updateScopes(scopes: {id: number, purpose: string, optional: boolean}[]): Promise<string> {
    return api.post(scopes,'/scopes')
        .notFound((err) => {
          throw new ResourceNotFoundError(err.message);
        })
        .badRequest((err) => {
          throw new ServerError(err.message);
        })
        .error(409, error => { 
            throw new ConflictError()
         })
        .internalError((err) => {
          throw new ServerError(err.message);
        }).json()
}


export function deleteAccount(): Promise<any> {
    return api.delete('/')
        .notFound((err) => {
          throw new ResourceNotFoundError(err.message);
        })
        .badRequest((err) => {
          throw new ServerError(err.message);
        })
        .error(409, error => { 
            throw new ConflictError()
         })
        .internalError((err) => {
          throw new ServerError(err.message);
        }).json()
}

export function updateEmail(email: string): Promise<any> {
    return api.patch({email}, '/contact')
        .notFound((err) => {
          throw new ResourceNotFoundError(err.message);
        })
        .badRequest((err) => {
          throw new ServerError(err.message);
        })
        .error(409, error => { 
            throw new ConflictError()
         })
        .internalError((err) => {
          throw new ServerError(err.message);
        }).json()
}


export function getContactEmail(): Promise<string> {
    return api.get('/contact')
        .notFound((err) => {
          throw new ResourceNotFoundError(err.message);
        })
        .badRequest((err) => {
          throw new ServerError(err.message);
        })
        .error(409, error => { 
            throw new ConflictError()
         })
        .internalError((err) => {
          throw new ServerError(err.message);
        }).json()
}
