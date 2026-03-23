import { DashboardUser } from "./dashboard/types";

/**
 * Gets avatar name form the user's information
 * If username exist, returns the username
 * If not, but name and surname exists, returns a string '<name> <surname>'
 * If not, return the name
 * If not, user's surname
 * If everything else fails, return email that should always be present
 * @param user user's data 
 * @returns 
 */
export function getAvatarName(user: DashboardUser): string {
  if (user.username) {
    return user.username;
  }
  if (user.name && user.surname) {
    return `${user.name} ${user.surname}`;
  }
  if (user.name) {
    return user.name;
  }
  if (user.surname) {
    return user.surname;
  }
  return user.email;
}

/**
 * Get user's name
 * If name and surname exists, returns a string '<name> <surname>'
 * If not, return the name
 * If not, user's surname
 * If not, username
 * If everything else fails, return email that should always be present
 * @param user user's data 
 * @returns 
 */
export function getUserName(user: DashboardUser): string {
  if (user.name && user.surname) {
    return `${user.name} ${user.surname}`;
  }
  if (user.name) {
    return user.name;
  }
  if (user.surname) {
    return user.surname;
  }
  if (user.username) {
    return user.username;
  }
  return user.email;
}

/**
 * Handles different image formats
 * If image is a link or propper base64, it just returns it
 * Else, adds to the image the `data:image/png;base64,` prefix
 * @param image image as string
 * @returns 
 */
export function base64Image(image: string): string {
  if (image.startsWith("http") || image.startsWith("data:image")) {
    return image;
  }
  return `data:image/png;base64,${image}`;
}

