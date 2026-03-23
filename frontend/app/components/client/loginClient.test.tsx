import '@testing-library/jest-dom'
import { renderLight, renderDark, screen, act, fireEvent } from '../../../test-utils';
import { LoginClientBanner } from "./LoginClientBanner"


describe('LoginClientBanner component', () => {
  it('renders logo', () => {
    renderLight(<LoginClientBanner name={"name"} logo={"logo"}/>);

    const logo = screen.getByLabelText('Company logo');

    expect(logo).toBeVisible()
  })

  it('renders name', () => {
    renderLight(<LoginClientBanner name={"name"} logo={"logo"}/>);

    const name = screen.getByText('name');

    expect(name).toBeVisible()
  })

})