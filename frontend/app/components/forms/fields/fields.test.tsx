import '@testing-library/jest-dom'
import { renderLight, screen } from '../../../../test-utils';
import {MfaPinInput, LoginPinInput} from "./PinInputs";


describe('Pin Input component', () => {
  it('renders', () => {
    renderLight(
    <MfaPinInput />);

    const button = screen.getByLabelText('Input the code here');

    expect(button).toBeVisible()
  })

  it('renders', () => {
    renderLight(
    <LoginPinInput/>);

    const button = screen.getByLabelText('Input the code here');

    expect(button.ariaDisabled)
  })
})
