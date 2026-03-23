import * as crypto from 'node:crypto';

/**
 * Check if password was breached
 * @param password : password
 * @returns boolean indicator, where true means the password was breached
 */
export async function checkBreach(password: string): Promise<boolean> {
    const { prefix, suffix } = getPasswordHash(password);
    let data = await getPwned(prefix);
    let exists = existsInBreach(suffix, data);
    return exists;
  }

  /**
   * Creates password hash with SHA1
   * @param password  : password
   * @returns hash separated into prefix (the first 5 characters), and suffic
   */
 export function getPasswordHash(password: string): { prefix: string; suffix: string } {
    var shasum = crypto.createHash('sha1');
    shasum.update(password);
    let hashed = shasum.digest('hex');
    return { prefix: hashed.substring(0, 5), suffix: hashed.substring(5) }
  }

  /**
   * Checks the password suffix in list of breached
   * @param suffix password hash suffix (without first 5 characters)
   * @param data list of hashes returned from Have I Been Pwnd
   * @returns boolean if suffix exists in the list
   */
 export function existsInBreach(suffix: string, data: string[]): boolean {
    let found = false;
    data.forEach((candidate: string) => {
      const info = candidate.split(":");
      if (info[0].toLowerCase() == suffix) {
        found = true;
      }
    });
    return found;
  }

  /**
   * Sends the request to the Have I Been Pwnd API
   * @param hash password prefix 
   * @returns list of hashes that match the send hash
   */
 export async function getPwned(hash: string): Promise<string[]> {
    let response = await fetch(`https://api.pwnedpasswords.com/range/${hash}`);
    let responseText = await response.text();
    return responseText.split("\n");
  }
