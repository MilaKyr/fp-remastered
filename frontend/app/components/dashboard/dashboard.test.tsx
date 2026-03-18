import '@testing-library/jest-dom'
import { renderLight, renderDark, screen, act, } from '../../../test-utils';
import Header from "./Header";
import { AppShell } from '@mantine/core';


describe('Header component', () => {
  it('renders logo', () => {
    renderLight(
    <AppShell><Header opened={true} toggle={() => {}}/></AppShell>);

    const button = screen.getByLabelText('Noone.click logo');

    expect(button).toBeVisible()
  })

  it('renders toggle', () => {
    renderLight(
    <AppShell><Header opened={true} toggle={() => {}}/></AppShell>);

    const button = screen.getByLabelText('Noone.click logo mini');

    expect(button.ariaDisabled)
  })
})
