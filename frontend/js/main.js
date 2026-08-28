// Main app entry point
import { setupAuthPages, logout, isLoggedIn, getUserId } from './auth.js';
import { setupDashboard } from './dashboard.js';

async function initApp() {
    // Check if user is already logged in
    if (isLoggedIn()) {
        const userId = getUserId();
        if (userId) {
            await setupDashboard(userId);
            return;
        }
    }

    // Show auth pages if not logged in
    setupAuthPages((userId) => {
        setupDashboard(userId);
    });
}

// Initialize app when DOM is ready
document.addEventListener('DOMContentLoaded', initApp);
