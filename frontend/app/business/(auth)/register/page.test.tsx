import '@testing-library/jest-dom'
import RegistrationForm from './page';
import { renderLight, renderDark, screen, act, fireEvent } from '@/test-utils';


jest.mock("next/navigation", () => ({
    useRouter() {
        return {
            prefetch: () => null
        };
    },
    useSearchParams() {
        return {
            get: () => null
        };
    }
}));

describe('RegistrationForm', () => {
    it('renders correctly', () => {
        const { container } = renderLight(<RegistrationForm />)
        expect(container).toMatchSnapshot()
    });

    it('welcome visible', () => {
        renderLight(<RegistrationForm />);

        const msg = screen.getByText('Welcome to Noone!');

        expect(msg).toBeVisible()
    });

    it('info visible', () => {
        renderLight(<RegistrationForm />);

        const msg = screen.getByText("We're thrilled you decided to do business with us!");
        expect(msg).toBeVisible()
    })

    it('continue button', () => {
        renderLight(<RegistrationForm />);

        const btn = screen.getByText('Sign up');
        expect(btn).toBeVisible()
    })

    it('email field', () => {
        renderLight(<RegistrationForm />);

        const field = screen.getByPlaceholderText('you@noone.com');
        expect(field).toBeVisible()
    })

     it('name field', () => {
        renderLight(<RegistrationForm />);

        const field = screen.getByText('Company Legal Name');
        expect(field).toBeVisible()
    })

    it('logo field', () => {
        renderLight(<RegistrationForm />);

        const field = screen.getByText('Company Logo');
        expect(field).toBeVisible()
    })  
})