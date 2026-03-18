import '@testing-library/jest-dom'
import { renderLight, screen, renderHook, act } from '../../../../test-utils';
import {MfaPinInput, LoginPinInput} from "./PinInputs";
import  { PhotoFieldSecondary } from "./Personal"
import { useForm } from '@mantine/form';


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


describe('PhotoFieldSecondary component', () => {
  it('renders', () => {

    renderLight(
      <PhotoFieldSecondary setFile={() => {}}  />);

    const button = screen.getByText('Upload image');

    expect(button).toBeVisible()
  })
})