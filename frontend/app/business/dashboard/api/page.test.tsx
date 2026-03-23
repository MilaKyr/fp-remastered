import '@testing-library/jest-dom'
import ApiDoc from './page';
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

describe('ApiDoc', () => {
    it('renders correctly', () => {
        const { container } = renderLight(<ApiDoc />)
        expect(container).toMatchSnapshot()
    });

})