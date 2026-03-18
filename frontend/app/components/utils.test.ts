import { getUserName, base64Image, getAvatarName } from "./utils";

test('get name and surname', () => {
    const fakeUser = {
        id: "id",
        email: "email",
        last_authenticated: [2023, 19, 1],
        photo: "photo",
        name: "name",
        surname: "surname",
        username: "username",
        otp_enabled: false
    }
  expect(getUserName(fakeUser)).toBe('name surname');
});


test('get name', () => {
    const fakeUser = {
        id: "id",
        email: "email",
        last_authenticated: [2023, 19, 1],
        photo: "photo",
        name: "name",
        surname: undefined,
        username: "username",
        otp_enabled: false
    }
  expect(getUserName(fakeUser)).toBe('name');
});


test('get surname', () => {
    const fakeUser = {
        id: "id",
        email: "email",
        last_authenticated: [2023, 19, 1],
        name: undefined,
        photo: "photo",
        surname: "surname",
        username: "username",
        otp_enabled: false
    }
  expect(getUserName(fakeUser)).toBe('surname');
});

test('get username', () => {
    const fakeUser = {
        id: "id",
        email: "email",
        last_authenticated: [2023, 19, 1],
        name: undefined,
        photo: "photo",
        surname: undefined,
        username: "username",
        otp_enabled: false
    }
  expect(getUserName(fakeUser)).toBe('username');
});

test('get email', () => {
    const fakeUser = {
        id: "id",
        email: "email",
        last_authenticated: [2023, 19, 1],
        name: undefined,
        photo: "photo",
        surname: undefined,
        username: undefined,
        otp_enabled: false
    }
  expect(getUserName(fakeUser)).toBe('email');
});

test('get image is https', () => {
  expect(base64Image("https://123.0.0.1:494/img.png")).toBe('https://123.0.0.1:494/img.png');
});


test('get image is incomplete base64', () => {
  expect(base64Image("asfsadgadfgfdsadf")).toBe('data:image/png;base64,asfsadgadfgfdsadf');
});


test('get avatar username', () => {
     const fakeUser = {
        id: "id",
        email: "email",
        last_authenticated: [2023, 19, 1],
        name: undefined,
        photo: "photo",
        surname: "surname",
        username: "username",
        otp_enabled: false
    }
  expect(getAvatarName(fakeUser)).toBe('username');
});

test('get avatar name and surname', () => {
     const fakeUser = {
        id: "id",
        email: "email",
        last_authenticated: [2023, 19, 1],
        name: "name",
        photo: "photo",
        surname: "surname",
        username: undefined,
        otp_enabled: false
    }
  expect(getAvatarName(fakeUser)).toBe('name surname');
});


test('get avatar name ', () => {
     const fakeUser = {
        id: "id",
        email: "email",
        last_authenticated: [2023, 19, 1],
        name: "name",
        photo: "photo",
        surname: undefined,
        username: undefined,
        otp_enabled: false
    }
  expect(getAvatarName(fakeUser)).toBe('name');
});

test('get avatar surname', () => {
     const fakeUser = {
        id: "id",
        email: "email",
        last_authenticated: [2023, 19, 1],
        name: undefined,
        photo: "photo",
        surname: "surname",
        username: undefined,
        otp_enabled: false
    }
  expect(getAvatarName(fakeUser)).toBe('surname');
});


test('get avatar email', () => {
     const fakeUser = {
        id: "id",
        email: "email",
        last_authenticated: [2023, 19, 1],
        name: undefined,
        photo: "photo",
        surname: undefined,
        username: undefined,
        otp_enabled: false
    }
  expect(getAvatarName(fakeUser)).toBe('email');
});