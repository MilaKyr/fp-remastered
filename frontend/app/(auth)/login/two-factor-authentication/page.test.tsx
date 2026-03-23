import '@testing-library/jest-dom'
import { renderLight } from '@/test-utils';
import TwoFactorAuth from "./page";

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

global.fetch = jest.fn(() =>
  Promise.resolve({
    json: () => Promise.resolve({ test: 100 }),
  }),
) as jest.Mock;


it('renders correctly', () => {
  const { container } = renderLight(<TwoFactorAuth />)
  expect(container).toMatchSnapshot()
});