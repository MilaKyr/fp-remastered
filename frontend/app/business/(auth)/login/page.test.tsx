import '@testing-library/jest-dom'
import LoginForm from './page';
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

describe('cleanSearchParams', () => {
    it('renders correctly', () => {
        const { container } = renderLight(<LoginForm />)
        expect(container).toMatchSnapshot()
    });

    it('has form visible', () => {
        renderLight(<LoginForm />);

        const emailField = screen.getByText('Your company email');

        expect(emailField).toBeVisible()
    });

    it('has a welcome message', () => {
        renderLight(<LoginForm />);

        const welcome = screen.getByText('Welcome back to NoOne!');
        expect(welcome).toBeVisible()
    })

    it('continue button', () => {
        renderLight(<LoginForm />);

        const btn = screen.getByText('Continue');
        expect(btn).toBeVisible()
    })

})
