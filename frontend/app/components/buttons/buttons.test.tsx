import '@testing-library/jest-dom'
import { renderLight, renderDark, screen, act, fireEvent } from '../../../test-utils';
import { CopyButton } from "./CopyButton"
import { ThemeColorIcon } from "./ThemeColorIcon";
import { UserButton } from "./UserButton";


describe('CopyButton component', () => {
  it('renders button', () => {
    renderLight(<CopyButton value="abc"/>);

    const button = screen.getByRole('button');

    expect(button).toBeVisible()
  })
})

describe('ThemeColorIcon component', () => {
  it('renders button', () => {
    renderLight(<ThemeColorIcon/>);

    const button = screen.getByRole('button');

    expect(button).toBeVisible()

  })

  it('renders dark button', () => {
    renderDark(<ThemeColorIcon/>);

    const button = screen.getByRole('button');

    expect(button).toBeVisible()

  })
})

describe('UserButton component', () => {
  it('renders button', () => {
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
    const logout = jest.fn();
    renderLight(<UserButton user={fakeUser} onLogout={logout} />);

    const button = screen.getByRole('button');
    act(() => {
      button.dispatchEvent(new MouseEvent("click", { bubbles: true }));
    });

    expect(logout).toHaveBeenCalledTimes(1);

  })

  it('has image', () => {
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
    const logout = jest.fn();
    renderLight(<UserButton user={fakeUser} onLogout={logout} />);

    const image = screen.getByAltText('Avatar');

    expect(image).toBeVisible();

  })

  it(' has name', () => {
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
    const logout = jest.fn();
    renderLight(<UserButton user={fakeUser} onLogout={logout} />);

    const name = screen.getByText('name surname');

    expect(name).toHaveTextContent('name surname');

  })
})
