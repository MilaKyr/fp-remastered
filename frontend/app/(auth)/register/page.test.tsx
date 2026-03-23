import '@testing-library/jest-dom'
import RegistrationForm from "./page";
import { renderLight } from '@/test-utils';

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


it('renders correctly', () => {
  const { container } = renderLight(<RegistrationForm />)
  expect(container).toMatchSnapshot()
});
