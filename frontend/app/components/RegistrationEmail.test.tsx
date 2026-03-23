import '@testing-library/jest-dom'
import { renderLight, renderDark, screen, act, } from '@/test-utils';
import {RegistrationEmail} from "./RegistrationEmail";


describe('RegistrationEmail component', () => {
  it('renders image', () => {
    renderLight(<RegistrationEmail email={"some_email"}/>);

    const text = screen.getByText('We’ve sent an activation link to some_email — please check your inbox (and spam folder, just in case!).');

    expect(text).toBeVisible()
  })

})
