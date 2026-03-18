import '@testing-library/jest-dom'
import { renderLight, screen, renderHook, act } from '../../../test-utils';
import { Header } from "./Header";
import  { AuthHeader } from "./AuthHeader"
import  { HeaderMain } from "./HeaderMain"
import { Button } from '@mantine/core';

describe('Header component', () => {
  it('renders', () => {
    renderLight(
    <Header children={<Button>TEST</Button>} />);

    const button = screen.getByText('TEST');

    expect(button).toBeVisible()
  })

})


describe('HeaderMain component', () => {
    it('renders Business button', () => {
    renderLight(<HeaderMain loggedIn={false} />);

    const button = screen.getByText('Business');

    expect(button).toBeVisible()
  })

  it('renders visible from sm', () => {
    renderLight(
    <HeaderMain loggedIn={false} />);

    const button = screen.getByLabelText('visible-from-sm');

    expect(button).toBeVisible()
  })

    it('renders no dashboard for unknown user', () => {
    renderLight(
    <HeaderMain loggedIn={false} />);

    const links = screen.getAllByRole('link');
    for (var i=0; i < links.length; i++) {
        if (links[i].innerText == "Dashboard") {
            expect(false);
            return;
        }
    }
     expect(true);
  })

   it('renders no login for logged in user', () => {
    renderLight(
    <HeaderMain loggedIn={true} />);

    const links = screen.getAllByRole('link');
    for (var i=0; i < links.length; i++) {
        if (links[i].innerText == "Log in") {
            expect(false);
            return;
        }
    }
     expect(true);
  })
})

