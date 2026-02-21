import { DashboardUser } from "./dashboard/types";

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

export function base64Image(image: string): string {
  if (image.startsWith("http") || image.startsWith("data:image")) {
    return image;
  }
  return `data:image/png;base64,${image}`;
}
