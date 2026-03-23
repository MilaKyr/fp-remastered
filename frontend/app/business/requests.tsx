import wretch, { WretchResponse } from "wretch";
import {ResourceNotFoundError, ServerError, UnauthorisedError, ConflictError} from "@/app/components/errorTypes";
import { Client, ClientCredentials } from "./types";

/**
 * Wretcher instance to request RP's data from the backend 
 */
const api = wretch(`${process.env.NEXT_PUBLIC_HTTP_ADDRESS}/api/business`)
  .accept("application/json")
  .options({ "credentials": "include" })
;

/**
 * Request data based on the present cookie
 * @returns Client data
 */
export async function getClientData(): Promise<Client> {
    return api.get('/')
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
 * Request assigned currently scope to the RP
 * @returns list of objects which contain scope type, purpose, key and whether it is an optional scope
 */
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

/**
 * Request registered URLs
 * @returns list of urls
 */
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

/**
 * Starts the registration process
 * @param email: RP's contact email
 * @param name: RP company name
 * @param logo: RP's logo
 * @returns request status
 */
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

/**
 * Completes the registration process
 * @param email: RP's contact email
 * @param code: Code sent on provided email
 * @returns request status
 */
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

/**
 * Updates authorisation
 * @param method: authorisation method
 * @param key: public key
 * @param redirects: redirect URLs
 * @returns request status
 */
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

/**
 * Gets authorisation information
 * @returns ClientCredentials
 */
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

/**
 * Gets the domain file
 * @returns wretch response
 */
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

/**
 * Gets the features file
 * @returns wretch response
 */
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

/**
 * Updates RP's scopes
 * @param scopes: list of scopes
 * @returns verification status. Indicates if the change in scopes changed the status to InReview
 */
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

/**
 * Deletes RP's account
 */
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

/**
 * Updates RP's contact email
 * @param email: new email
 */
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

/**
 * Gets RP's contact email
 * @returns email as string
 */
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
